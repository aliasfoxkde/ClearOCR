#!/usr/bin/env python3
"""Evaluate INT8 quantization of PP-OCRv6 Small models."""

import json
import os
from pathlib import Path

import onnx
from onnxruntime.quantization import quantize_dynamic, QuantType

HERE = Path(__file__).parent
MODELS_DIR = HERE / "models"
RESULTS_DIR = HERE / "results"

def quantize_model(input_path: Path, output_path: Path) -> dict:
    """Quantize a single ONNX model and return size comparison."""
    print(f"Quantizing {input_path.name}...")
    
    # Get original size
    original_size = input_path.stat().st_size
    
    # Apply dynamic quantization (INT8)
    quantize_dynamic(
        model_input=str(input_path),
        model_output=str(output_path),
        weight_type=QuantType.QUInt8,
    )
    
    # Get quantized size
    quantized_size = output_path.stat().st_size
    
    return {
        "original_bytes": original_size,
        "quantized_bytes": quantized_size,
        "original_mb": original_size / 1e6,
        "quantized_mb": quantized_size / 1e6,
        "reduction_pct": (1 - quantized_size / original_size) * 100,
    }

def main():
    print("=== PP-OCRv6 Small INT8 Quantization Evaluation ===\n")
    
    # Quantize detection model
    det_input = MODELS_DIR / "PaddlePaddle__PP-OCRv6_small_det_onnx" / "inference.onnx"
    det_output = MODELS_DIR / "PaddlePaddle__PP-OCRv6_small_det_onnx" / "inference_int8.onnx"
    det_stats = quantize_model(det_input, det_output)
    
    print(f"  Original:  {det_stats['original_mb']:.1f} MB")
    print(f"  Quantized: {det_stats['quantized_mb']:.1f} MB")
    print(f"  Reduction: {det_stats['reduction_pct']:.1f}%\n")
    
    # Quantize recognition model
    rec_input = MODELS_DIR / "PaddlePaddle__PP-OCRv6_small_rec_onnx" / "inference.onnx"
    rec_output = MODELS_DIR / "PaddlePaddle__PP-OCRv6_small_rec_onnx" / "inference_int8.onnx"
    rec_stats = quantize_model(rec_input, rec_output)
    
    print(f"  Original:  {rec_stats['original_mb']:.1f} MB")
    print(f"  Quantized: {rec_stats['quantized_mb']:.1f} MB")
    print(f"  Reduction: {rec_stats['reduction_pct']:.1f}%\n")
    
    # Summary
    total_original = det_stats['original_mb'] + rec_stats['original_mb']
    total_quantized = det_stats['quantized_mb'] + rec_stats['quantized_mb']
    
    print("=== Summary ===")
    print(f"Total original:  {total_original:.1f} MB")
    print(f"Total quantized: {total_quantized:.1f} MB")
    print(f"Total reduction: {(1 - total_quantized/total_original)*100:.1f}%")
    
    # Save results
    results = {
        "detection": det_stats,
        "recognition": rec_stats,
        "total_original_mb": total_original,
        "total_quantized_mb": total_quantized,
        "total_reduction_pct": (1 - total_quantized/total_original) * 100,
    }
    
    output_file = RESULTS_DIR / "quantization_int8.json"
    output_file.parent.mkdir(exist_ok=True)
    output_file.write_text(json.dumps(results, indent=2))
    print(f"\nResults saved to {output_file}")

if __name__ == "__main__":
    main()