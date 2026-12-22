# Risk Register

| ID | Risk | Impact | Mitigation / trigger |
|---|---|---|---|
| R-01 | Classical OCR scope expands beyond evidence | False claims and poor UX | Restrict MVP domain; publish corpus envelope; abstain |
| R-02 | Confidence score mistaken for probability | Silent recognition errors | Calibrate on held-out data; report false acceptance |
| R-03 | Dataset/font licensing unclear | Distribution/legal exposure | Provenance manifest; block unverified artifacts |
| R-04 | OCRia model terms restrict redistribution/use | Model distribution blocked | Keep weights separate; exact license review |
| R-05 | ONNX operators unsupported in browser/native runtime | Model fallback fails on target | Component-level compatibility tests |
| R-06 | Browser memory/thread constraints | Mobile tab crashes | Worker execution, bounded images, memory tests |
| R-07 | API/MCP creates local service attack surface | Local data exposure | Explicit opt-in, loopback bind, auth/origin protections |
| R-08 | Malformed images cause decompression/resource exhaustion | DoS/crashes | Decode limits, fuzzing, time/memory caps |
| R-09 | Overbuilt crate structure slows iteration | Maintenance burden | Start with minimal crates; split only for real boundaries |
| R-10 | Benchmarks are not reproducible | Invalid performance claims | Pin corpus, command, runtime, hardware, revision |
