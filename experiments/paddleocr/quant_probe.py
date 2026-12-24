#!/usr/bin/env python3
"""Probe which quantization schemes ORT 1.32 can actually apply to PP-OCRv6
det/rec ONNX graphs (CNNs with dynamic Resize shapes).

Schemes probed:
  fp16            - float16 weight conversion
  int8_dynamic    - weight-only dynamic quantization (QUInt8)
  int8_static     - weights+activations static quantization (needs calibration)
  int4_static     - 4-bit weights (QUInt4/QInt4) static quantization
  fp8_static      - FP8 E4M3 weights static quantization

For each: does conversion succeed, does the model load in ORT, does a
representative inference run without shape errors?
"""
from __future__ import annotations

import sys
import traceback
from pathlib import Path

import numpy as np
import onnx
import onnxruntime as ort

HERE = Path(__file__).resolve().parent
MODELS = HERE / "models"
PROBE_DIR = HERE / "results" / "quant_probe"

DET = MODELS / "PaddlePaddle__PP-OCRv6_small_det_onnx" / "inference.onnx"
REC = MODELS / "PaddlePaddle__PP-OCRv6_small_rec_onnx" / "inference.onnx"


def probe_fp16(src: Path, dst: Path) -> str:
    from onnxruntime.transformers.float16 import convert_float_to_float16
    model = onnx.load(str(src))
    model_fp16 = convert_float_to_float16(model, keep_io_types=True)
    onnx.save(model_fp16, str(dst))
    return "converted"


def probe_int8_dynamic(src: Path, dst: Path) -> str:
    from onnxruntime.quantization import quantize_dynamic, QuantType
    quantize_dynamic(str(src), str(dst), weight_type=QuantType.QUInt8)
    return "converted"


def probe_int8_static(src: Path, dst: Path, calib) -> str:
    from onnxruntime.quantization import quantize_static, CalibrationMethod, QuantType
    quantize_static(str(src), str(dst), calibration_data=calib,
                    calibration_method=CalibrationMethod.MinMax,
                    per_channel=True)
    return "converted"


def probe_int4_static(src: Path, dst: Path, calib) -> str:
    from onnxruntime.quantization import quantize_static, CalibrationMethod, QuantType
    quantize_static(str(src), str(dst), calibration_data=calib,
                    calibration_method=CalibrationMethod.MinMax,
                    weight_type=QuantType.QUInt4, per_channel=True)
    return "converted"


def probe_fp8_static(src: Path, dst: Path, calib) -> str:
    from onnxruntime.quantization import quantize_static, CalibrationMethod, QuantType
    quantize_static(str(src), str(dst), calibration_data=calib,
                    calibration_method=CalibrationMethod.MinMax,
                    weight_type=QuantType.QFLOAT8E4M3FN, per_channel=True)
    return "converted"


def try_load_and_run(path: Path, input_shape: tuple) -> str:
    """Load model and run one inference; return status string."""
    try:
        sess = ort.InferenceSession(str(path), providers=["CPUExecutionProvider"])
    except Exception as e:
        return f"LOAD FAIL: {type(e).__name__}: {str(e)[:120]}"
    try:
        name = sess.get_inputs()[0].name
        x = np.random.randn(*input_shape).astype(np.float32) * 0.5
        out = sess.run(None, {name: x})
        return f"OK (out shape {out[0].shape})"
    except Exception as e:
        return f"RUN FAIL: {type(e).__name__}: {str(e)[:160]}"


def main():
    PROBE_DIR.mkdir(parents=True, exist_ok=True)
    # Representative input shapes: det (1,3,480,640)-ish, rec (1,3,48,W)
    det_shape = (1, 3, 96, 128)
    rec_shape = (1, 3, 48, 160)

    # Dummy calibration data (for static probes; real calibration later)
    det_calib = [{"input": np.random.randn(*det_shape).astype(np.float32) * 0.5}
                 for _ in range(2)]
    # find actual input name
    det_model = onnx.load(str(DET))
    det_input_name = det_model.graph.input[0].name
    rec_model = onnx.load(str(REC))
    rec_input_name = rec_model.graph.input[0].name
    det_calib = [{det_input_name: np.random.randn(*det_shape).astype(np.float32) * 0.5}
                 for _ in range(2)]
    rec_calib = [{rec_input_name: np.random.randn(*rec_shape).astype(np.float32) * 0.5}
                 for _ in range(2)]

    probes = [
        ("fp16", probe_fp16, det_shape, None),
        ("int8_dynamic", probe_int8_dynamic, det_shape, None),
        ("int8_static", probe_int8_static, det_shape, det_calib),
        ("int4_static", probe_int4_static, det_shape, det_calib),
        ("fp8_static", probe_fp8_static, det_shape, det_calib),
    ]

    print(f"=== Quantization feasibility probe (PP-OCRv6 Small) ===\n")
    for model_name, src, shape in [("det", DET, det_shape), ("rec", REC, rec_shape)]:
        print(f"--- {model_name} model ({src.stat().st_size/1e6:.1f} MB) ---")
        calib = det_calib if model_name == "det" else rec_calib
        for scheme, fn, _, _ in probes:
            dst = PROBE_DIR / f"{model_name}_{scheme}.onnx"
            try:
                if fn in (probe_int8_static, probe_int4_static, probe_fp8_static):
                    status = fn(src, dst, calib)
                else:
                    status = fn(src, dst)
            except Exception as e:
                print(f"  {scheme:15s} CONVERT FAIL: {type(e).__name__}: {str(e)[:140]}")
                continue
            size_mb = dst.stat().st_size / 1e6
            run_status = try_load_and_run(dst, shape)
            print(f"  {scheme:15s} {size_mb:6.1f} MB  {run_status}")
        print()


if __name__ == "__main__":
    main()