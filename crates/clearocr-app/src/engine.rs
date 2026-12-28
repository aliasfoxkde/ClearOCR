//! Engine provider/capability registry (APP-007).
//!
//! Adapters select an OCR engine through this registry instead of hard-coding
//! one. The registry is explicit and testable: providers are registered by
//! id, capabilities are declared per provider, and selection is independent of
//! any UI or transport.
//!
//! The deterministic classical engine remains experimental; the registry does
//! not claim production quality for it.

use clearocr_core::{
    decode_image, from_classical_result, recognize, ContractError, OcrDocument, OcrError,
    OcrOptions,
};
use image::DynamicImage;
use thiserror::Error;

/// Capabilities an engine provider declares.
///
/// These are capability *claims*, not quality guarantees. The deterministic
/// engine is experimental and must not be presented as production OCR.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[allow(clippy::struct_excessive_bools)]
pub struct EngineCapabilities {
    /// Whether the engine can abstain on uncertain regions.
    pub abstention: bool,
    /// Whether the engine emits calibrated confidence scores.
    pub calibrated: bool,
    /// Whether the engine supports multilingual recognition.
    pub multilingual: bool,
    /// Whether the engine can run in a browser WASM context.
    pub wasm: bool,
    /// Whether the engine requires neural model assets.
    pub requires_model: bool,
}

/// A request to run an engine on a decoded image.
#[derive(Debug, Clone, Copy)]
pub struct EngineRequest<'a> {
    /// Decoded source image.
    pub image: &'a DynamicImage,
    /// Engine options (thresholds, model selection, etc.).
    pub options: &'a OcrOptions,
    /// Document identifier for the shared contract.
    pub document_id: &'a str,
}

/// Errors returned by engine providers and the registry.
#[derive(Debug, Error)]
pub enum EngineError {
    /// No provider is registered under the requested id.
    #[error("unknown engine: {0}")]
    UnknownEngine(String),
    /// The requested engine is registered but not available.
    #[error("engine unavailable: {0}")]
    Unavailable(String),
    /// The engine failed while recognizing the image.
    #[error("recognition failed: {0}")]
    Recognition(#[from] OcrError),
    /// The engine result violated the shared contract.
    #[error("contract violation: {0}")]
    Contract(#[from] ContractError),
    /// Image decoding failed before the engine ran.
    #[error("decode failed: {0}")]
    Decode(#[from] clearocr_core::ImageDecodeError),
    /// The engine's model assets or runtime could not be loaded.
    ///
    /// Only produced by the optional neural engine (feature `inference`);
    /// the deterministic classical engine never loads model assets.
    #[cfg(feature = "inference")]
    #[error("model load failed: {0}")]
    Model(#[from] clearocr_model::ModelError),
}

/// An OCR engine provider registered in the [`EngineRegistry`].
///
/// Implementations must be deterministic and must not perform network access.
pub trait EngineProvider: Send + Sync + std::fmt::Debug {
    /// Stable engine identifier, e.g. `classical-template-baseline`.
    fn id(&self) -> &'static str;

    /// Engine version string.
    fn version(&self) -> &'static str;

    /// Capability claims for this engine.
    fn capabilities(&self) -> EngineCapabilities;

    /// Whether the engine can currently run (assets present, runtime ready).
    fn is_available(&self) -> bool {
        true
    }

    /// Run recognition on a decoded image.
    ///
    /// # Errors
    ///
    /// Returns [`EngineError::Recognition`] if OCR fails, or
    /// [`EngineError::Contract`] if the result violates contract geometry.
    fn recognize(&self, request: EngineRequest<'_>) -> Result<OcrDocument, EngineError>;
}

/// The deterministic classical engine (Otsu + connected components + 5x7
/// templates). Experimental; not production OCR.
#[derive(Debug, Clone, Default)]
pub struct ClassicalEngine;

impl EngineProvider for ClassicalEngine {
    fn id(&self) -> &'static str {
        "classical-template-baseline"
    }

    fn version(&self) -> &'static str {
        env!("CARGO_PKG_VERSION")
    }

    fn capabilities(&self) -> EngineCapabilities {
        EngineCapabilities {
            abstention: true,
            calibrated: false,
            multilingual: false,
            wasm: true,
            requires_model: false,
        }
    }

    fn recognize(&self, request: EngineRequest<'_>) -> Result<OcrDocument, EngineError> {
        let (width, height) = (request.image.width(), request.image.height());
        let result = recognize(request.image, request.options)?;
        let document = from_classical_result(&result, width, height, request.document_id)?;
        Ok(document)
    }
}

/// A registry of engine providers keyed by id.
#[derive(Default)]
pub struct EngineRegistry {
    providers: Vec<Box<dyn EngineProvider>>,
}

impl std::fmt::Debug for EngineRegistry {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("EngineRegistry")
            .field(
                "providers",
                &self.providers.iter().map(|p| p.id()).collect::<Vec<_>>(),
            )
            .finish()
    }
}

impl EngineRegistry {
    /// Create an empty registry.
    pub fn new() -> Self {
        Self::default()
    }

    /// Register a provider. Later registrations with the same id replace
    /// earlier ones.
    pub fn register(&mut self, provider: Box<dyn EngineProvider>) {
        self.providers.retain(|p| p.id() != provider.id());
        self.providers.push(provider);
    }

    /// Look up a provider by id.
    pub fn get(&self, id: &str) -> Option<&dyn EngineProvider> {
        self.providers.iter().find(|p| p.id() == id).map(|p| &**p)
    }

    /// List registered provider ids in registration order.
    pub fn ids(&self) -> Vec<&'static str> {
        self.providers.iter().map(|p| p.id()).collect()
    }

    /// Select a provider by id.
    ///
    /// # Errors
    ///
    /// Returns [`EngineError::UnknownEngine`] if no provider has the id, or
    /// [`EngineError::Unavailable`] if the provider reports it cannot run.
    pub fn select(&self, id: &str) -> Result<&dyn EngineProvider, EngineError> {
        let provider = self
            .get(id)
            .ok_or_else(|| EngineError::UnknownEngine(id.to_owned()))?;
        if !provider.is_available() {
            return Err(EngineError::Unavailable(id.to_owned()));
        }
        Ok(provider)
    }

    /// Select the first available provider whose capabilities satisfy every
    /// required capability.
    ///
    /// # Errors
    ///
    /// Returns [`EngineError::UnknownEngine`] if no registered provider
    /// satisfies the requirements.
    pub fn select_by_capability(
        &self,
        required: EngineCapabilities,
    ) -> Result<&dyn EngineProvider, EngineError> {
        self.providers
            .iter()
            .find(|p| {
                p.is_available()
                    && (!required.abstention || p.capabilities().abstention)
                    && (!required.calibrated || p.capabilities().calibrated)
                    && (!required.multilingual || p.capabilities().multilingual)
                    && (!required.wasm || p.capabilities().wasm)
                    && (!required.requires_model || p.capabilities().requires_model)
            })
            .map(|p| &**p)
            .ok_or_else(|| EngineError::UnknownEngine("no provider satisfies requirements".into()))
    }

    /// Run the provider registered under `id` on raw image bytes.
    ///
    /// # Errors
    ///
    /// Returns [`EngineError::Decode`] if the image cannot be decoded,
    /// [`EngineError::UnknownEngine`]/[`EngineError::Unavailable`] if the
    /// engine cannot be selected, or [`EngineError::Recognition`]/
    /// [`EngineError::Contract`] if the engine fails.
    pub fn recognize_bytes(
        &self,
        id: &str,
        bytes: &[u8],
        options: &OcrOptions,
        document_id: &str,
    ) -> Result<OcrDocument, EngineError> {
        let provider = self.select(id)?;
        let image = decode_image(bytes)?;
        provider.recognize(EngineRequest {
            image: &image,
            options,
            document_id,
        })
    }
}

/// Build a registry containing the deterministic classical engine.
pub fn default_registry() -> EngineRegistry {
    let mut registry = EngineRegistry::new();
    registry.register(Box::new(ClassicalEngine));
    registry
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;
    use image::{GrayImage, Luma};

    /// A test-only fake provider. Not a real engine; used to exercise the
    /// registry without network access or model assets.
    #[derive(Debug)]
    struct FakeEngine {
        id: &'static str,
        available: bool,
        capabilities: EngineCapabilities,
    }

    impl EngineProvider for FakeEngine {
        fn id(&self) -> &'static str {
            self.id
        }

        fn version(&self) -> &'static str {
            "0.0.0-test"
        }

        fn capabilities(&self) -> EngineCapabilities {
            self.capabilities
        }

        fn is_available(&self) -> bool {
            self.available
        }

        fn recognize(&self, request: EngineRequest<'_>) -> Result<OcrDocument, EngineError> {
            let (width, height) = (request.image.width(), request.image.height());
            let result = recognize(request.image, request.options)?;
            let document = from_classical_result(&result, width, height, request.document_id)?;
            Ok(document)
        }
    }

    fn fake(id: &'static str, available: bool, caps: EngineCapabilities) -> FakeEngine {
        FakeEngine {
            id,
            available,
            capabilities: caps,
        }
    }

    fn blank_image() -> DynamicImage {
        DynamicImage::ImageLuma8(GrayImage::from_pixel(16, 16, Luma([255])))
    }

    #[test]
    fn default_registry_contains_classical_engine() {
        let registry = default_registry();
        assert!(registry.ids().contains(&"classical-template-baseline"));
        let provider = registry.select("classical-template-baseline").unwrap();
        assert!(provider.capabilities().abstention);
        assert!(!provider.capabilities().calibrated);
    }

    #[test]
    fn select_unknown_engine_is_typed_error() {
        let registry = default_registry();
        let err = registry.select("nope").unwrap_err();
        assert!(matches!(err, EngineError::UnknownEngine(id) if id == "nope"));
    }

    #[test]
    fn unavailable_provider_is_rejected() {
        let mut registry = EngineRegistry::new();
        registry.register(Box::new(fake(
            "offline",
            false,
            EngineCapabilities::default(),
        )));
        let err = registry.select("offline").unwrap_err();
        assert!(matches!(err, EngineError::Unavailable(id) if id == "offline"));
    }

    #[test]
    fn capability_selection_picks_first_match() {
        let mut registry = EngineRegistry::new();
        registry.register(Box::new(fake("plain", true, EngineCapabilities::default())));
        registry.register(Box::new(fake(
            "calibrated",
            true,
            EngineCapabilities {
                calibrated: true,
                ..EngineCapabilities::default()
            },
        )));
        let provider = registry
            .select_by_capability(EngineCapabilities {
                calibrated: true,
                ..EngineCapabilities::default()
            })
            .unwrap();
        assert_eq!(provider.id(), "calibrated");
    }

    #[test]
    fn capability_selection_skips_unavailable() {
        let mut registry = EngineRegistry::new();
        registry.register(Box::new(fake(
            "offline",
            false,
            EngineCapabilities::default(),
        )));
        registry.register(Box::new(fake(
            "online",
            true,
            EngineCapabilities {
                abstention: true,
                ..EngineCapabilities::default()
            },
        )));
        let provider = registry
            .select_by_capability(EngineCapabilities {
                abstention: true,
                ..EngineCapabilities::default()
            })
            .unwrap();
        assert_eq!(provider.id(), "online");
    }

    #[test]
    fn capability_selection_without_match_is_error() {
        let mut registry = EngineRegistry::new();
        registry.register(Box::new(fake("plain", true, EngineCapabilities::default())));
        let err = registry
            .select_by_capability(EngineCapabilities {
                multilingual: true,
                ..EngineCapabilities::default()
            })
            .unwrap_err();
        assert!(matches!(err, EngineError::UnknownEngine(_)));
    }

    #[test]
    fn error_isolation_between_providers() {
        // A provider that always fails must not affect other providers.
        #[derive(Debug)]
        struct FailingEngine;
        impl EngineProvider for FailingEngine {
            fn id(&self) -> &'static str {
                "failing"
            }
            fn version(&self) -> &'static str {
                "0.0.0-test"
            }
            fn capabilities(&self) -> EngineCapabilities {
                EngineCapabilities::default()
            }
            fn recognize(&self, _request: EngineRequest<'_>) -> Result<OcrDocument, EngineError> {
                Err(EngineError::Recognition(OcrError::EmptyImage))
            }
        }

        let mut registry = EngineRegistry::new();
        registry.register(Box::new(FailingEngine));
        registry.register(Box::new(ClassicalEngine));

        let image = blank_image();
        let options = OcrOptions::default();
        let failing = registry.select("failing").unwrap();
        let err = failing
            .recognize(EngineRequest {
                image: &image,
                options: &options,
                document_id: "doc",
            })
            .unwrap_err();
        assert!(matches!(err, EngineError::Recognition(_)));

        // The classical engine still works after the failing provider errored.
        let classical = registry.select("classical-template-baseline").unwrap();
        let doc = classical
            .recognize(EngineRequest {
                image: &image,
                options: &options,
                document_id: "doc",
            })
            .unwrap();
        assert_eq!(doc.document_id, "doc");
    }

    #[test]
    fn recognize_bytes_decodes_and_runs_selected_engine() {
        let registry = default_registry();
        let image = blank_image();
        let mut bytes = std::io::Cursor::new(Vec::new());
        image.write_to(&mut bytes, image::ImageFormat::Png).unwrap();
        let doc = registry
            .recognize_bytes(
                "classical-template-baseline",
                bytes.get_ref(),
                &OcrOptions::default(),
                "doc-bytes",
            )
            .unwrap();
        assert_eq!(doc.document_id, "doc-bytes");
    }

    #[test]
    fn recognize_bytes_rejects_malformed_image() {
        let registry = default_registry();
        let err = registry
            .recognize_bytes(
                "classical-template-baseline",
                b"not an image",
                &OcrOptions::default(),
                "doc-bad",
            )
            .unwrap_err();
        assert!(matches!(err, EngineError::Decode(_)));
    }

    #[test]
    fn registration_replaces_same_id() {
        let mut registry = EngineRegistry::new();
        registry.register(Box::new(fake("dup", true, EngineCapabilities::default())));
        registry.register(Box::new(fake(
            "dup",
            true,
            EngineCapabilities {
                calibrated: true,
                ..EngineCapabilities::default()
            },
        )));
        assert_eq!(registry.ids().len(), 1);
        assert!(registry.select("dup").unwrap().capabilities().calibrated);
    }
}
