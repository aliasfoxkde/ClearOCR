#!/usr/bin/env python3
"""Quantization matrix experiment for PP-OCRv6 Small.

Tests each quantization scheme through the FULL pipeline (det + rec + CTC)
using the real preprocessing from native/pipeline.py, then scores against
ground truth. Measures size, latency, and peak RSS per scheme.

Schemes:
  fp32          - baseline (original models)
  fp16          - float16 weight conversion
  int8_dynamic  - weight-only dynamic quantization
  int8_static   - weights+activations static quantization (corpus calibration)
  int4_static   - 4-bit weights static quantization
  fp8_static    - FP8 E4M3 weights static quantization

Usage:
  python3 quant_matrix.py [--tier small] [--schemes fp32,fp16,...]
"""
from __future__ import annotations

import argparse
import json
import resource
import sys
import time
from pathlib import Path

import cv2
import numpy as np
import onnx
import onnxruntime as ort
import yaml

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE / "native"))
from pipeline import (  # noqa: E402
    load_session, det_resize, normalize, order_points, unclip, get_mini_boxes,
    box_score_fast, db_postprocess, rec_crop, ctc_decode,
    DET_THRESH, DET_BOX_THRESH, DET_UNCLIP_RATIO, DET_MIN_SIZE,
)

MODELS = HERE / "models"
CORPUS = HERE / "corpus"
RESULTS = HERE / "results"
QUANT_DIR = RESULTS / "quant_models"


def get_charset(tier: str) -> list[str]:
    rdir = MODELS / f"PaddlePaddle__PP-OCRv6_{tier}_rec_onnx"
    rec_yml = yaml.safe_load((rdir / "inference.yml").read_text())
    return rec_yml["PostProcess"]["character_dict"] + [" "]


def run_det(det_sess, img: np.ndarray):
    """Run detection, return list of quads in original image coords."""
    resized, (ratio_h, ratio_w) = det_resize(img)
    x = normalize(resized)
    t0 = time.perf_counter()
    pred = det_sess.run(None, {det_sess.get_inputs()[0].name: x})[0]
    t_det = time.perf_counter() - t0
    h, w = img.shape[:2]
    regions = db_postprocess(pred, (ratio_h, ratio_w), (h, w))
    return regions, t_det * 1000


def run_rec(rec_sess, img: np.ndarray, quad: np.ndarray, charset: list[str]):
    """Run recognition on a cropped quad, return (text, conf)."""
    crop = rec_crop(img, quad)
    t0 = time.perf_counter()
    logits = rec_sess.run(None, {rec_sess.get_inputs()[0].name: crop})[0]
    t_rec = time.perf_counter() - t0
    text, conf = ctc_decode(logits[0], charset)
    return text, conf, t_rec * 1000


def run_full_pipeline(image_path: Path, det_sess, rec_sess, charset):
    img = cv2.imread(str(image_path))
    regions, t_det = run_det(det_sess, img)
    lines = []
    t_rec_total = 0.0
    for quad, score in regions:
        text, conf, t_rec = run_rec(rec_sess, img, quad, charset)
        t_rec_total += t_rec
        if text:
            lines.append({"text": text, "score": round(conf, 4),
                          "quad": quad.tolist()})
    return {"image": str(image_path), "det_ms": round(t_det, 1),
            "rec_ms": round(t_rec_total, 1), "lines": lines}


class ListCalibrationReader:
    """Wrap a list of dicts into a CalibrationDataReader-compatible object."""
    def __init__(self, data: list[dict]):
        self._data = data
        self._index = 0

    def get_next(self):
        if self._index >= len(self._data):
            return None
        item = self._data[self._index]
        self._index += 1
        return item

    def __len__(self):
        return len(self._data)


def build_calibration(tier: str, model_kind: str, n_samples: int = 8,
                      uniform_shape: bool = False):
    """Build calibration data from the corpus using FP32 models.

    Args:
        uniform_shape: If True, force all samples to the same shape
                       (required for FP8 Distribution calibration).
    """
    gt = json.loads((CORPUS / "ground_truth.json").read_text())
    charset = get_charset(tier)

    if model_kind == "det":
        mdir = MODELS / f"PaddlePaddle__PP-OCRv6_{tier}_det_onnx"
        sess = load_session(mdir / "inference.onnx")
        input_name = sess.get_inputs()[0].name
        data = []
        for doc in gt[:n_samples]:
            img = cv2.imread(str(CORPUS / doc["image"]))
            resized, _ = det_resize(img)
            if uniform_shape:
                # Force uniform 320x320 for FP8 Distribution calibration
                target_h, target_w = 320, 320
                h, w = resized.shape[:2]
                if h > target_h or w > target_w:
                    scale = min(target_h / h, target_w / w)
                    resized = cv2.resize(resized, (int(w * scale), int(h * scale)))
                    h, w = resized.shape[:2]
                pad_h, pad_w = target_h - h, target_w - w
                resized = cv2.copyMakeBorder(resized, 0, pad_h, 0, pad_w,
                                             cv2.BORDER_CONSTANT, value=0)
            x = normalize(resized)
            data.append({input_name: x})
        return data
    else:  # rec
        # Generate rec inputs by running FP32 det on corpus images
        det_dir = MODELS / f"PaddlePaddle__PP-OCRv6_{tier}_det_onnx"
        det_sess = load_session(det_dir / "inference.onnx")
        rec_dir = MODELS / f"PaddlePaddle__PP-OCRv6_{tier}_rec_onnx"
        rec_model = onnx.load(str(rec_dir / "inference.onnx"))
        input_name = rec_model.graph.input[0].name

        data = []
        for doc in gt[:n_samples]:
            img = cv2.imread(str(CORPUS / doc["image"]))
            regions, _ = run_det(det_sess, img)
            for quad, score in regions[:3]:  # up to 3 crops per image
                crop = rec_crop(img, quad)
                if uniform_shape:
                    # Force uniform 48x160 for FP8 Distribution calibration
                    crop = cv2.resize(crop[0].transpose(1, 2, 0), (160, 48))
                    crop = crop.transpose(2, 0, 1)[None]
                data.append({input_name: crop})
                if len(data) >= n_samples * 3:
                    break
            if len(data) >= n_samples * 3:
                break
        return data


def convert_model(tier: str, kind: str, scheme: str) -> Path:
    """Convert a model to the given quantization scheme. Return output path."""
    src_dir = MODELS / f"PaddlePaddle__PP-OCRv6_{tier}_{kind}_onnx"
    src = src_dir / "inference.onnx"
    dst_dir = QUANT_DIR / f"{tier}_{kind}_{scheme}"
    dst_dir.mkdir(parents=True, exist_ok=True)
    dst = dst_dir / "inference.onnx"

    if dst.exists():
        return dst

    if scheme == "fp32":
        import shutil
        shutil.copy2(src, dst)
        # Also copy inference.yml for charset
        shutil.copy2(src_dir / "inference.yml", dst_dir / "inference.yml")
        return dst

    if scheme == "fp16":
        from onnxruntime.transformers.float16 import convert_float_to_float16
        model = onnx.load(str(src))
        model_fp16 = convert_float_to_float16(model, keep_io_types=True)
        onnx.save(model_fp16, str(dst))
        import shutil
        shutil.copy2(src_dir / "inference.yml", dst_dir / "inference.yml")
        return dst

    if scheme == "int8_dynamic":
        from onnxruntime.quantization import quantize_dynamic, QuantType
        quantize_dynamic(str(src), str(dst), weight_type=QuantType.QUInt8)
        import shutil
        shutil.copy2(src_dir / "inference.yml", dst_dir / "inference.yml")
        return dst

    if scheme in ("int8_static", "int4_static", "fp8_static"):
        from onnxruntime.quantization import (
            quantize_static, CalibrationMethod, QuantType, QuantFormat)
        calib = build_calibration(tier, kind, uniform_shape=(scheme == "fp8_static"))
        weight_type = {
            "int8_static": QuantType.QInt8,
            "int4_static": QuantType.QUInt4,
            "fp8_static": QuantType.QFLOAT8E4M3FN,
        }[scheme]
        # FP8 requires Distribution calibration method and matching activation type
        is_fp8 = (scheme == "fp8_static")
        calib_method = (CalibrationMethod.Distribution if is_fp8
                        else CalibrationMethod.MinMax)
        # per_channel=True causes DequantizeLinear axis issues in ORT 1.32 for rec models
        per_channel = (scheme == "int4_static")  # int4 works with per-channel
        activation_type = (QuantType.QFLOAT8E4M3FN if is_fp8 else QuantType.QInt8)
        quantize_static(
            str(src), str(dst),
            calibration_data_reader=ListCalibrationReader(calib),
            calibrate_method=calib_method,
            per_channel=per_channel,
            weight_type=weight_type,
            activation_type=activation_type,
            quant_format=QuantFormat.QDQ,
        )
        import shutil
        shutil.copy2(src_dir / "inference.yml", dst_dir / "inference.yml")
        return dst

    raise ValueError(f"Unknown scheme: {scheme}")


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--tier", default="small")
    ap.add_argument("--schemes", default="fp32,fp16,int8_dynamic,int8_static,int4_static,fp8_static")
    args = ap.parse_args()

    schemes = args.schemes.split(",")
    gt = json.loads((CORPUS / "ground_truth.json").read_text())
    charset = get_charset(args.tier)

    print(f"=== Quantization Matrix: PP-OCRv6 {args.tier.capitalize()} ===\n")
    print(f"{'scheme':15s} {'det_MB':>7s} {'rec_MB':>7s} {'total_MB':>8s} "
          f"{'det_ms':>7s} {'rec_ms':>7s} {'RSS_MB':>7s}")
    print("-" * 70)

    all_results = {}
    for scheme in schemes:
        try:
            det_path = convert_model(args.tier, "det", scheme)
            rec_path = convert_model(args.tier, "rec", scheme)
        except Exception as e:
            print(f"{scheme:15s} CONVERT FAIL: {type(e).__name__}: {str(e)[:80]}")
            all_results[scheme] = {"status": "convert_fail", "error": str(e)}
            continue

        det_mb = det_path.stat().st_size / 1e6
        rec_mb = rec_path.stat().st_size / 1e6

        try:
            det_sess = load_session(det_path)
            rec_sess = load_session(rec_path)
        except Exception as e:
            print(f"{scheme:15s} LOAD FAIL: {type(e).__name__}: {str(e)[:80]}")
            all_results[scheme] = {"status": "load_fail", "error": str(e)}
            continue

        results = []
        total_det_ms = 0.0
        total_rec_ms = 0.0
        peak_rss = 0
        errors = 0
        for doc in gt:
            try:
                r = run_full_pipeline(CORPUS / doc["image"], det_sess, rec_sess, charset)
                r["id"] = doc["id"]
                r["slice"] = doc["slice"]
                results.append(r)
                total_det_ms += r["det_ms"]
                total_rec_ms += r["rec_ms"]
                peak_rss = max(peak_rss, resource.getrusage(resource.RUSAGE_SELF).ru_maxrss)
            except Exception as e:
                errors += 1
                print(f"  {doc['id']}: RUN FAIL {str(e)[:80]}")

        avg_det = total_det_ms / len(gt) if gt else 0
        avg_rec = total_rec_ms / len(gt) if gt else 0
        rss_mb = peak_rss / 1024

        out_file = RESULTS / f"quant_{args.tier}_{scheme}.json"
        out_file.write_text(json.dumps(results, indent=2, ensure_ascii=False) + "\n")

        status = "OK" if errors == 0 else f"{errors} ERRORS"
        print(f"{scheme:15s} {det_mb:7.1f} {rec_mb:7.1f} {det_mb+rec_mb:8.1f} "
              f"{avg_det:7.1f} {avg_rec:7.1f} {rss_mb:7.1f}  {status}")

        all_results[scheme] = {
            "status": "ok" if errors == 0 else "partial",
            "det_mb": det_mb, "rec_mb": rec_mb,
            "avg_det_ms": avg_det, "avg_rec_ms": avg_rec,
            "peak_rss_mb": rss_mb, "errors": errors,
            "results_file": str(out_file),
        }

    # Save summary
    summary_file = RESULTS / f"quant_matrix_{args.tier}.json"
    summary_file.write_text(json.dumps(all_results, indent=2) + "\n")
    print(f"\nSummary: {summary_file}")


if __name__ == "__main__":
    main()