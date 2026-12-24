//! Native `PDFium` integration test for an explicitly configured runtime binary.

use std::path::Path;

use clearocr_core::PageSource;
use clearocr_pdf::PdfiumRuntime;

#[test]
#[ignore = "requires a pinned PDFium binary; set CLEAROCR_PDFIUM_PATH to exercise native integration"]
fn renders_extracts_and_preserves_source_geometry() -> Result<(), Box<dyn std::error::Error>> {
    let library_path = std::env::var_os("CLEAROCR_PDFIUM_PATH")
        .ok_or("CLEAROCR_PDFIUM_PATH must point to an explicitly installed PDFium library")?;
    let runtime = PdfiumRuntime::bind(Path::new(&library_path))?;
    let document = runtime.open(
        include_bytes!("../../../web/app/tests/fixtures/synthetic-two-page.pdf").to_vec(),
        None,
    )?;

    assert_eq!(document.page_count(), 2);
    let first_text = document.extract_embedded_text(0)?;
    assert!(
        first_text.contains("ClearOCR synthetic PDF first page"),
        "{first_text:?}"
    );
    let first_page = document.render_page(0, 144)?;
    assert_eq!(
        first_page.rgba.len(),
        first_page.width as usize * first_page.height as usize * 4
    );
    assert!(matches!(
        first_page.source,
        PageSource::Pdf {
            rotation_degrees: 0,
            ..
        }
    ));

    let second_text = document.extract_embedded_text(1)?;
    assert!(second_text.contains("Unicode: café"), "{second_text:?}");
    let second_page = document.render_page(1, 144)?;
    assert!(matches!(
        second_page.source,
        PageSource::Pdf {
            rotation_degrees: 90,
            ..
        }
    ));
    Ok(())
}
