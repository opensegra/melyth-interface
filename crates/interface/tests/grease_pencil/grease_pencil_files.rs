use melyth_action_values::curves::geometry::CurveType;
use melyth_geometry::curve_curves_core::curves_geometry::CurvesGeometryRules;
use melyth_grease_pencil::file_formats::grease_pencil_export_shapes::ExportFrame;
use melyth_grease_pencil::file_formats::grease_pencil_export_shapes::ExportLayer;
use melyth_grease_pencil::file_formats::grease_pencil_export_shapes::ExportPage;
use melyth_grease_pencil::file_formats::grease_pencil_export_shapes::ExportPaint;
use melyth_grease_pencil::file_formats::grease_pencil_export_shapes::ExportPath;
use melyth_grease_pencil::file_formats::grease_pencil_export_shapes::ExportShape;
use melyth_grease_pencil::file_formats::grease_pencil_pdf_export::pdf_document;
use melyth_grease_pencil::file_formats::grease_pencil_svg_export::hex_color;
use melyth_grease_pencil::file_formats::grease_pencil_svg_export::svg_document;
use melyth_grease_pencil::file_formats::grease_pencil_svg_import::SvgImportSettings;
use melyth_grease_pencil::file_formats::grease_pencil_svg_import::imported_grease_pencil;
use melyth_grease_pencil::file_formats::svg_shape_reading::SvgPaint;
use melyth_grease_pencil::file_formats::svg_shape_reading::svg_shapes;
use melyth_grease_pencil_core::stroke_attributes::{FILL_ID, ints_or_default};

const SQUARE_SVG: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" width="100" height="100">
  <g id="ink"><rect x="0" y="0" width="96" height="96" fill="#ff0000" stroke="#000000" stroke-width="2"/></g>
  <path d="M 0 0 L 96 0" fill="none" stroke="blue"/>
</svg>"##;

#[test]
fn shapes_keep_their_group_paint_and_millimetre_units() {
    let shapes = svg_shapes(SQUARE_SVG).expect("parse");

    assert_eq!(shapes.len(), 2);
    assert_eq!(shapes[0].parent_id, "ink");
    assert!(matches!(shapes[0].fill, SvgPaint::Color(color) if (color.x - 1.0).abs() < 1e-5));
    assert!((shapes[0].paths[0].points[1].position.x - 25.4).abs() < 1e-3);
    assert!(matches!(shapes[1].fill, SvgPaint::None));
}

#[test]
fn import_names_layers_like_the_reference_and_makes_bezier_strokes() {
    let shapes = svg_shapes(SQUARE_SVG).expect("parse");
    let imported =
        imported_grease_pencil(&shapes, &SvgImportSettings { recenter_bounds: false, ..SvgImportSettings::default() });

    assert_eq!(imported.layers.iter().map(|layer| layer.name.as_str()).collect::<Vec<_>>(), vec!["ink", "Layer_002"]);
    assert_eq!(imported.material_names, vec!["Both".to_owned(), "Stroke".to_owned()]);
    assert!(imported.layers[0].strokes.is_single_type(CurveType::Bezier));
    assert_eq!(ints_or_default(&imported.layers[0].strokes, FILL_ID), vec![1]);
    assert!(imported.layers[0].strokes.cyclic()[0]);

    let corner = imported.layers[0].strokes.positions()[1];

    assert!((corner.x - 0.254).abs() < 1e-4, "{corner:?}");
    assert!(corner.y.abs() < 1e-6);
}

fn single_square_page() -> ExportPage {
    ExportPage {
        size_pixels: glam::Vec2::new(10.0, 10.0),
        offset_pixels: glam::Vec2::ZERO,
        is_camera: false,
        frames: vec![ExportFrame {
            frame: 1,
            layers: vec![ExportLayer {
                object_name: "Stroke".to_owned(),
                layer_name: "Lines".to_owned(),
                shapes: vec![ExportShape {
                    paths: vec![ExportPath {
                        points: vec![glam::Vec2::ZERO, glam::Vec2::new(10.0, 0.0), glam::Vec2::new(10.0, 10.0)],
                        closed: true,
                    }],
                    paint: ExportPaint::Fill {
                        color: glam::Vec4::new(1.0, 0.0, 0.0, 1.0),
                        opacity: 0.5,
                        non_zero: false,
                    },
                }],
            }],
        }],
    }
}

#[test]
fn svg_export_writes_flipped_paths_with_fill_opacity() {
    let document = svg_document(&single_square_page(), false, 24.0);

    assert!(document.contains("M0,10 L10,10 L10,0 Z"), "{document}");
    assert!(document.contains("fill=\"#FF0000\""));
    assert!(document.contains("fill-opacity=\"0.5\""));
    assert_eq!(hex_color(glam::Vec4::new(0.214_041_14, 0.214_041_14, 0.214_041_14, 1.0)), "#808080");
}

#[test]
fn pdf_export_has_a_valid_cross_reference_table() {
    let bytes = pdf_document(&single_square_page());
    let text = String::from_utf8(bytes).expect("ascii");
    let start = text.rfind("startxref\n").expect("startxref") + "startxref\n".len();
    let offset: usize = text[start..].lines().next().expect("offset").parse().expect("number");

    assert!(text.starts_with("%PDF-1.4"));
    assert!(text[offset..].starts_with("xref"));
    assert!(text.contains("/ca 0.5000"));
    assert!(text.contains("f*"));
}
