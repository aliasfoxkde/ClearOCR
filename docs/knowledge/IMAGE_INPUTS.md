# Image Input Contract

This is a proposed input contract; exact formats and limits must be implemented and tested before being advertised.

## Initial support candidates

Start with common static raster formats supported by a maintained decoder. Treat JPEG, PNG and WebP as candidates; do not claim support until round-trip and malformed-input tests pass. Animated images, multi-page TIFF/PDF, SVG, RAW and camera formats are separate scope decisions.

## Required behavior

- Inspect encoded size and dimensions before allocating decoded pixel buffers where the decoder permits.
- Enforce maximum width, height, total pixels, frame count, memory and processing time.
- Normalize orientation consistently and document whether metadata is preserved.
- Define alpha compositing/background policy explicitly.
- Define color-profile, grayscale, bit-depth and channel-order behavior.
- Reject malformed, truncated, unsupported or resource-exhausting files with typed errors.
- Never trust file extensions or MIME type alone.

## Test matrix

Valid baseline images; grayscale/RGB/RGBA; palette PNG; alpha; EXIF orientation; unusual ICC profiles; low/high bit depth; huge dimensions; tiny images; malformed headers; truncated payloads; decompression bombs; unsupported animation/multipage input.
