/**
 * Image preparation transforms for OCR preprocessing.
 * 
 * All transforms preserve the source image and produce a new prepared image.
 * Transform mappings allow OCR results to be mapped back to source coordinates.
 */

export type RotationDegrees = 0 | 90 | 180 | 270;

export type TonalAdjustments = {
  brightness: number; // -100 to 100
  contrast: number;   // -100 to 100
  threshold: number | null; // null = no threshold, 0-255 = fixed threshold
};

export type CropRegion = {
  x: number;
  y: number;
  width: number;
  height: number;
};

export type ImageTransform = {
  rotation: RotationDegrees;
  tonal: TonalAdjustments;
  crop: CropRegion | null;
  scale: number; // 1.0 = no scaling, >1 = upscale, <1 = downscale
};

export type TransformMapping = {
  /** Source image dimensions */
  sourceWidth: number;
  sourceHeight: number;
  /** Prepared image dimensions */
  preparedWidth: number;
  preparedHeight: number;
  /** Transform from prepared coordinates to source coordinates */
  preparedToSource: {
    /** Scale X factor */
    scaleX: number;
    /** Scale Y factor */
    scaleY: number;
    /** Translation X */
    translateX: number;
    /** Translation Y */
    translateY: number;
    /** Rotation in degrees (0, 90, 180, 270) */
    rotation: RotationDegrees;
  };
};

export const defaultTransform: ImageTransform = {
  rotation: 0,
  tonal: { brightness: 0, contrast: 0, threshold: null },
  crop: null,
  scale: 1.0,
};

/**
 * Apply tonal adjustments to image data.
 * Returns a new ImageData with adjustments applied.
 */
export function applyTonalAdjustments(
  imageData: ImageData,
  adjustments: TonalAdjustments
): ImageData {
  const { brightness, contrast, threshold } = adjustments;
  
  // Skip if no adjustments
  if (brightness === 0 && contrast === 0 && threshold === null) {
    return imageData;
  }
  
  const output = new ImageData(
    new Uint8ClampedArray(imageData.data),
    imageData.width,
    imageData.height
  );
  
  const contrastFactor = (259.0 * (contrast + 255.0)) / (255.0 * (259.0 - contrast));
  
  for (let i = 0; i < output.data.length; i += 4) {
    // Convert to grayscale
    const r = output.data[i];
    const g = output.data[i + 1];
    const b = output.data[i + 2];
    const gray = 0.299 * r + 0.587 * g + 0.114 * b;
    
    // Apply contrast and brightness
    let adjusted = contrastFactor * (gray - 128.0) + 128.0 + brightness;
    adjusted = Math.max(0, Math.min(255, Math.round(adjusted)));
    
    // Apply threshold if enabled
    if (threshold !== null) {
      adjusted = adjusted < threshold ? 0 : 255;
    }
    
    // Write back as grayscale
    output.data[i] = adjusted;
    output.data[i + 1] = adjusted;
    output.data[i + 2] = adjusted;
    // Alpha channel unchanged
  }
  
  return output;
}

/**
 * Rotate image data by right-angle degrees.
 * Returns a new ImageData with rotation applied.
 */
export function rotateImageData(
  imageData: ImageData,
  degrees: RotationDegrees
): ImageData {
  if (degrees === 0) {
    return imageData;
  }
  
  const { width, height, data } = imageData;
  
  if (degrees === 90 || degrees === 270) {
    // Swap dimensions
    const rotated = new ImageData(height, width);
    
    for (let y = 0; y < height; y++) {
      for (let x = 0; x < width; x++) {
        const srcIdx = (y * width + x) * 4;
        let dstX: number, dstY: number;
        
        if (degrees === 90) {
          // 90° clockwise: (x, y) -> (height - 1 - y, x)
          dstX = height - 1 - y;
          dstY = x;
        } else {
          // 270° clockwise: (x, y) -> (y, width - 1 - x)
          dstX = y;
          dstY = width - 1 - x;
        }
        
        const dstIdx = (dstY * height + dstX) * 4;
        rotated.data[dstIdx] = data[srcIdx];
        rotated.data[dstIdx + 1] = data[srcIdx + 1];
        rotated.data[dstIdx + 2] = data[srcIdx + 2];
        rotated.data[dstIdx + 3] = data[srcIdx + 3];
      }
    }
    
    return rotated;
  } else if (degrees === 180) {
    const rotated = new ImageData(width, height);
    
    for (let y = 0; y < height; y++) {
      for (let x = 0; x < width; x++) {
        const srcIdx = (y * width + x) * 4;
        const dstIdx = ((height - 1 - y) * width + (width - 1 - x)) * 4;
        
        rotated.data[dstIdx] = data[srcIdx];
        rotated.data[dstIdx + 1] = data[srcIdx + 1];
        rotated.data[dstIdx + 2] = data[srcIdx + 2];
        rotated.data[dstIdx + 3] = data[srcIdx + 3];
      }
    }
    
    return rotated;
  }
  
  return imageData;
}

/**
 * Crop image data to the specified region.
 * Returns a new ImageData with the crop applied.
 */
export function cropImageData(
  imageData: ImageData,
  crop: CropRegion
): ImageData {
  const { x, y, width, height } = crop;
  
  // Validate crop region
  if (x < 0 || y < 0 || width <= 0 || height <= 0) {
    return imageData;
  }
  if (x + width > imageData.width || y + height > imageData.height) {
    return imageData;
  }
  
  const cropped = new ImageData(width, height);
  
  for (let row = 0; row < height; row++) {
    for (let col = 0; col < width; col++) {
      const srcIdx = ((y + row) * imageData.width + (x + col)) * 4;
      const dstIdx = (row * width + col) * 4;
      
      cropped.data[dstIdx] = imageData.data[srcIdx];
      cropped.data[dstIdx + 1] = imageData.data[srcIdx + 1];
      cropped.data[dstIdx + 2] = imageData.data[srcIdx + 2];
      cropped.data[dstIdx + 3] = imageData.data[srcIdx + 3];
    }
  }
  
  return cropped;
}

/**
 * Scale image data by the specified factor.
 * Returns a new ImageData with scaling applied.
 */
export function scaleImageData(
  imageData: ImageData,
  scale: number
): ImageData {
  if (scale === 1.0) {
    return imageData;
  }
  
  const newWidth = Math.round(imageData.width * scale);
  const newHeight = Math.round(imageData.height * scale);
  
  if (newWidth <= 0 || newHeight <= 0) {
    return imageData;
  }
  
  // Use canvas for high-quality scaling
  const canvas = new OffscreenCanvas(imageData.width, imageData.height);
  const ctx = canvas.getContext("2d");
  if (!ctx) {
    return imageData;
  }
  
  ctx.putImageData(imageData, 0, 0);
  
  const scaledCanvas = new OffscreenCanvas(newWidth, newHeight);
  const scaledCtx = scaledCanvas.getContext("2d");
  if (!scaledCtx) {
    return imageData;
  }
  
  scaledCtx.imageSmoothingEnabled = true;
  scaledCtx.imageSmoothingQuality = "high";
  scaledCtx.drawImage(canvas, 0, 0, newWidth, newHeight);
  
  return scaledCtx.getImageData(0, 0, newWidth, newHeight);
}

/**
 * Apply all transforms to image data and compute the transform mapping.
 * Returns the prepared image data and the mapping from prepared to source coordinates.
 */
export function applyTransforms(
  imageData: ImageData,
  transform: ImageTransform
): { prepared: ImageData; mapping: TransformMapping } {
  const sourceWidth = imageData.width;
  const sourceHeight = imageData.height;
  
  let current = imageData;
  
  // Apply crop first (before rotation/scaling)
  if (transform.crop) {
    current = cropImageData(current, transform.crop);
  }
  
  // Apply rotation
  if (transform.rotation !== 0) {
    current = rotateImageData(current, transform.rotation);
  }
  
  // Apply scaling
  if (transform.scale !== 1.0) {
    current = scaleImageData(current, transform.scale);
  }
  
  // Apply tonal adjustments last
  current = applyTonalAdjustments(current, transform.tonal);
  
  // Compute transform mapping
  const preparedWidth = current.width;
  const preparedHeight = current.height;
  
  // Determine the effective crop offset (if any)
  const cropOffsetX = transform.crop?.x ?? 0;
  const cropOffsetY = transform.crop?.y ?? 0;
  
  // Compute scale factors
  const scaleX = sourceWidth / preparedWidth;
  const scaleY = sourceHeight / preparedHeight;
  
  // Compute translation based on rotation and crop
  let translateX = cropOffsetX;
  let translateY = cropOffsetY;
  
  // Adjust translation for rotation
  if (transform.rotation === 90) {
    translateX = cropOffsetX;
    translateY = sourceHeight - cropOffsetY - (transform.crop?.height ?? sourceHeight);
  } else if (transform.rotation === 180) {
    translateX = sourceWidth - cropOffsetX - (transform.crop?.width ?? sourceWidth);
    translateY = sourceHeight - cropOffsetY - (transform.crop?.height ?? sourceHeight);
  } else if (transform.rotation === 270) {
    translateX = sourceWidth - cropOffsetX - (transform.crop?.width ?? sourceWidth);
    translateY = cropOffsetY;
  }
  
  const mapping: TransformMapping = {
    sourceWidth,
    sourceHeight,
    preparedWidth,
    preparedHeight,
    preparedToSource: {
      scaleX,
      scaleY,
      translateX,
      translateY,
      rotation: transform.rotation,
    },
  };
  
  return { prepared: current, mapping };
}

/**
 * Map a point from prepared coordinates to source coordinates.
 */
export function mapPointToSource(
  x: number,
  y: number,
  mapping: TransformMapping
): { x: number; y: number } {
  const { scaleX, scaleY, translateX, translateY, rotation } = mapping.preparedToSource;
  
  // Apply inverse rotation first
  let rx = x;
  let ry = y;
  
  if (rotation === 90) {
    // Inverse of 90° rotation: (x, y) -> (y, preparedWidth - 1 - x)
    rx = y;
    ry = mapping.preparedWidth - 1 - x;
  } else if (rotation === 180) {
    // Inverse of 180° rotation: (x, y) -> (preparedWidth - 1 - x, preparedHeight - 1 - y)
    rx = mapping.preparedWidth - 1 - x;
    ry = mapping.preparedHeight - 1 - y;
  } else if (rotation === 270) {
    // Inverse of 270° rotation: (x, y) -> (preparedHeight - 1 - y, x)
    rx = mapping.preparedHeight - 1 - y;
    ry = x;
  }
  
  // Apply scale and translation
  const sourceX = rx * scaleX + translateX;
  const sourceY = ry * scaleY + translateY;
  
  return { x: sourceX, y: sourceY };
}

/**
 * Map a bounding box from prepared coordinates to source coordinates.
 */
export function mapBoundsToSource(
  bounds: { x: number; y: number; width: number; height: number },
  mapping: TransformMapping
): { x: number; y: number; width: number; height: number } {
  const { x, y, width, height } = bounds;
  
  // Map corners
  const topLeft = mapPointToSource(x, y, mapping);
  const topRight = mapPointToSource(x + width, y, mapping);
  const bottomLeft = mapPointToSource(x, y + height, mapping);
  const bottomRight = mapPointToSource(x + width, y + height, mapping);
  
  // Compute bounding box of mapped corners
  const minX = Math.min(topLeft.x, topRight.x, bottomLeft.x, bottomRight.x);
  const minY = Math.min(topLeft.y, topRight.y, bottomLeft.y, bottomRight.y);
  const maxX = Math.max(topLeft.x, topRight.x, bottomLeft.x, bottomRight.x);
  const maxY = Math.max(topLeft.y, topRight.y, bottomLeft.y, bottomRight.y);
  
  return {
    x: minX,
    y: minY,
    width: maxX - minX,
    height: maxY - minY,
  };
}
