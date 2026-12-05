//! Cadatum fork: AutoCAD-compatible R2018 output and no producer signature.

use cadatum_dwg::{CadDocument, Color, DwgWriter, DxfVersion, DxfWriter, EntityType, MText, Vector3};

/// Group-code/value pairs of the first MTEXT record in an ASCII DXF.
fn mtext_pairs(dxf: &str) -> Vec<(String, String)> {
    let lines: Vec<&str> = dxf.lines().collect();
    let pairs: Vec<(String, String)> = lines
        .chunks(2)
        .filter(|pair| pair.len() == 2)
        .map(|pair| (pair[0].trim().to_string(), pair[1].trim().to_string()))
        .collect();
    let start = pairs
        .iter()
        .position(|(code, value)| code == "0" && value == "MTEXT")
        .expect("MTEXT record");
    pairs[start + 1..]
        .iter()
        .take_while(|(code, _)| code != "0")
        .cloned()
        .collect()
}

fn background_fill_document(color: Color, transparency: i32) -> CadDocument {
    let mut document = CadDocument::with_version(DxfVersion::AC1032);
    let mut text = MText::with_value("RL 79400", Vector3::new(1.0, 2.0, 0.0));
    text.rectangle_width = 700.0;
    text.background_fill_flags = 3;
    text.background_scale = 1.25;
    text.background_color = color;
    text.background_transparency = transparency;
    document
        .add_entity(EntityType::MText(Box::new(text)))
        .unwrap();
    document
}

fn write_dxf(document: &CadDocument) -> String {
    let bytes = DxfWriter::new(document)
        .with_version(DxfVersion::AC1032)
        .write_to_vec()
        .unwrap();
    String::from_utf8_lossy(&bytes).into_owned()
}

#[test]
fn true_color_background_fill_uses_autocad_tag_sequence() {
    let document = background_fill_document(Color::Rgb { r: 200, g: 200, b: 200 }, 0);
    let pairs = mtext_pairs(&write_dxf(&document));
    let codes: Vec<&str> = pairs.iter().map(|(code, _)| code.as_str()).collect();

    // 46 directly after 41, as standard DXF writers write it.
    let width = codes.iter().position(|c| *c == "41").unwrap();
    assert_eq!(codes[width + 1], "46");

    let fill = codes.iter().position(|c| *c == "90").unwrap();
    assert_eq!(&codes[fill..fill + 5], &["90", "63", "421", "45", "441"]);
    assert_eq!(pairs[fill + 2].1, "13158600");
    assert_eq!(pairs[fill + 4].1, "0", "zero transparency is still written");
}

#[test]
fn indexed_background_fill_omits_true_color() {
    let document = background_fill_document(Color::Index(5), 0);
    let pairs = mtext_pairs(&write_dxf(&document));
    let codes: Vec<&str> = pairs.iter().map(|(code, _)| code.as_str()).collect();
    let fill = codes.iter().position(|c| *c == "90").unwrap();
    assert_eq!(&codes[fill..fill + 4], &["90", "63", "45", "441"]);
    assert_eq!(pairs[fill + 1].1, "5");
}

#[test]
fn dxf_output_carries_no_producer_signature() {
    let document = background_fill_document(Color::Index(5), 0);
    let dxf = write_dxf(&document).to_ascii_lowercase();
    assert!(!dxf.contains("acadrust"));
}

#[test]
fn dwg_output_carries_no_producer_signature() {
    let document = background_fill_document(Color::Index(5), 0);
    let bytes = DwgWriter::write_to_vec(&document).unwrap();
    let ascii = String::from_utf8_lossy(&bytes).to_ascii_lowercase();
    let utf16: String = bytes
        .chunks(2)
        .filter(|pair| pair.len() == 2 && pair[1] == 0)
        .map(|pair| (pair[0] as char).to_ascii_lowercase())
        .collect();
    assert!(!ascii.contains("acadrust"));
    assert!(!utf16.contains("acadrust"));
}

/// Group-code/value pairs of the first record of `kind` in an ASCII DXF.
fn record_pairs(dxf: &str, kind: &str) -> Vec<(String, String)> {
    let lines: Vec<&str> = dxf.lines().collect();
    let pairs: Vec<(String, String)> = lines
        .chunks(2)
        .filter(|pair| pair.len() == 2)
        .map(|pair| (pair[0].trim().to_string(), pair[1].trim_end().to_string()))
        .collect();
    let start = pairs
        .iter()
        .position(|(code, value)| code == "0" && value.trim() == kind)
        .expect("record");
    pairs[start + 1..]
        .iter()
        .take_while(|(code, _)| code != "0")
        .cloned()
        .collect()
}

fn write_single(entity: EntityType) -> String {
    let mut document = CadDocument::with_version(DxfVersion::AC1032);
    document.add_entity(entity).unwrap();
    write_dxf(&document)
}

#[test]
fn hatch_elliptic_edge_angles_are_degrees_and_round_trip() {
    use cadatum_dwg::entities::{BoundaryEdge, BoundaryPath, EllipticArcEdge, Hatch};
    use cadatum_dwg::types::Vector2;
    let mut path = BoundaryPath::new();
    path.add_edge(BoundaryEdge::EllipticArc(EllipticArcEdge {
        center: Vector2::new(0.0, 0.0),
        major_axis_endpoint: Vector2::new(2.0, 0.0),
        minor_axis_ratio: 0.5,
        start_angle: std::f64::consts::FRAC_PI_2,
        end_angle: std::f64::consts::PI,
        counter_clockwise: true,
    }));
    let mut hatch = Hatch::solid();
    hatch.add_path(path);
    let mut document = CadDocument::with_version(DxfVersion::AC1032);
    let handle = document
        .add_entity(EntityType::Hatch(Box::new(hatch)))
        .unwrap();
    let bytes = DxfWriter::new(&document).write_to_vec().unwrap();
    let pairs = record_pairs(&String::from_utf8_lossy(&bytes), "HATCH");
    let angle = |code: &str| {
        pairs
            .iter()
            .find(|(c, _)| c == code)
            .map(|(_, v)| v.trim().parse::<f64>().unwrap())
            .unwrap()
    };
    assert!((angle("50") - 90.0).abs() < 1e-9);
    assert!((angle("51") - 180.0).abs() < 1e-9);

    let read = cadatum_dwg::DxfReader::from_reader(std::io::Cursor::new(bytes))
        .unwrap()
        .read()
        .unwrap();
    let Some(EntityType::Hatch(hatch)) = read.get_entity(handle) else { panic!() };
    let BoundaryEdge::EllipticArc(edge) = &hatch.paths[0].edges[0] else { panic!() };
    assert!((edge.start_angle - std::f64::consts::FRAC_PI_2).abs() < 1e-12);
    assert!((edge.end_angle - std::f64::consts::PI).abs() < 1e-12);
}

#[test]
fn plain_lwpolyline_is_written_compactly() {
    use cadatum_dwg::entities::LwPolyline;
    use cadatum_dwg::types::Vector2;
    let mut polyline = LwPolyline::from_points(vec![
        Vector2::new(0.0, 0.0),
        Vector2::new(1.0, 0.0),
        Vector2::new(1.0, 1.0),
    ]);
    polyline.vertices[1].bulge = 0.25;
    let pairs = record_pairs(&write_single(EntityType::LwPolyline(polyline)), "LWPOLYLINE");
    let count = |code: &str| pairs.iter().filter(|(c, _)| c == code).count();
    assert_eq!(count("38"), 0, "zero elevation is omitted");
    assert_eq!(count("43"), 1, "constant width replaces per-vertex widths");
    assert_eq!(count("40") + count("41"), 0);
    assert_eq!(count("42"), 1, "only the curved segment carries a bulge");
}

#[test]
fn polygonal_wipeout_boundary_is_closed() {
    use cadatum_dwg::entities::{Wipeout, WipeoutClipType};
    use cadatum_dwg::types::Vector2;
    let mut wipeout = Wipeout::new();
    wipeout.clip_type = WipeoutClipType::Polygonal;
    wipeout.clip_boundary_vertices = vec![
        Vector2::new(-0.5, -0.5),
        Vector2::new(0.5, -0.5),
        Vector2::new(0.5, 0.5),
        Vector2::new(-0.5, 0.5),
    ];
    let pairs = record_pairs(&write_single(EntityType::Wipeout(wipeout)), "WIPEOUT");
    let count = pairs.iter().find(|(c, _)| c == "91").unwrap().1.trim().to_string();
    assert_eq!(count, "5");
    let xs: Vec<&str> = pairs.iter().filter(|(c, _)| c == "14").map(|(_, v)| v.trim()).collect();
    assert_eq!(xs.first(), xs.last());
}

#[test]
fn control_characters_and_carets_use_caret_notation() {
    let text = MText::with_value("a\tb^ c\\S^ ;", Vector3::new(0.0, 0.0, 0.0));
    let pairs = record_pairs(&write_single(EntityType::MText(Box::new(text))), "MTEXT");
    let value = &pairs.iter().find(|(c, _)| c == "1").unwrap().1;
    assert_eq!(value, r"a^Ib^  c\S^  ;");
}

#[test]
fn proxy_object_string_stream_is_written_as_311_and_round_trips() {
    use cadatum_dwg::objects::{ObjectType, ProxyObject, ProxyPayload};
    let mut document = CadDocument::with_version(DxfVersion::AC1032);
    let owner = document.header.named_objects_dict_handle;
    let handle = document.allocate_handle();
    let proxy = ProxyObject {
        handle,
        owner,
        proxy_id: 499,
        class_id: 514,
        dwg_version: 31,
        maintenance_version: 105,
        payload: ProxyPayload::from_bits(&[0x40, 0x81, 0x80, 0x42, 0x42, 0x20], 44),
        text_payload: ProxyPayload::from_bits(&[0x41, 0x17, 0xC0], 20),
        ..Default::default()
    };
    document.objects.insert(handle, ObjectType::ProxyObject(proxy));
    let bytes = DxfWriter::new(&document)
        .with_version(DxfVersion::AC1032)
        .write_to_vec()
        .unwrap();
    let text = String::from_utf8_lossy(&bytes).into_owned();
    let pairs = record_pairs(&text, "ACAD_PROXY_OBJECT");
    let value = |code: &str| pairs.iter().find(|(c, _)| c == code).map(|(_, v)| v.trim().to_string());
    assert_eq!(value("162").as_deref(), Some("20"));
    assert_eq!(value("311").as_deref(), Some("4117C0"));
    assert_eq!(value("310").as_deref(), Some("408180424220"));

    let read = cadatum_dwg::DxfReader::from_reader(std::io::Cursor::new(bytes))
        .unwrap()
        .read()
        .unwrap();
    let Some(ObjectType::ProxyObject(proxy)) = read.objects.get(&handle) else { panic!() };
    assert_eq!(proxy.text_payload.bit_count, 20);
    assert_eq!(proxy.text_payload.data(), vec![0x41, 0x17, 0xC0]);
    assert_eq!(proxy.payload.data(), vec![0x40, 0x81, 0x80, 0x42, 0x42, 0x20]);
}

#[test]
fn reals_use_sixteen_significant_digits() {
    use cadatum_dwg::entities::Line;
    let line = Line::from_coords(
        0.09000000000000001,
        -7.68655459959e-5,
        6.123233995736766e-17,
        1.5707963267948966,
        1e20,
        420.0,
    );
    let pairs = record_pairs(&write_single(EntityType::Line(line)), "LINE");
    let value = |code: &str| pairs.iter().find(|(c, _)| c == code).unwrap().1.trim().to_string();
    assert_eq!(value("10"), "0.09");
    assert_eq!(value("20"), "-0.0000768655459959");
    // A tiny coordinate stays fixed; only direction vectors use exponents.
    assert_eq!(value("30"), "0.0000000000000001");
    assert_eq!(value("11"), "1.570796326794897");
    assert_eq!(value("21"), "1.000000000000000E+20");
    assert_eq!(value("31"), "420.0");
}

#[test]
fn tiny_direction_vector_components_use_exponent_form() {
    use cadatum_dwg::entities::Ellipse;
    let mut ellipse = Ellipse::new();
    ellipse.major_axis = Vector3::new(10.0, 6.123233995736766e-17, 0.0);
    let pairs = record_pairs(&write_single(EntityType::Ellipse(ellipse)), "ELLIPSE");
    let value = |code: &str| pairs.iter().find(|(c, _)| c == code).unwrap().1.trim().to_string();
    assert_eq!(value("11"), "10.0");
    assert_eq!(value("21"), "6.123233995736766E-17");
}

#[test]
fn polyline_vertices_inherit_the_parent_layer_when_they_have_none() {
    use cadatum_dwg::entities::Polyline3D;
    let mut polyline = Polyline3D::from_points(vec![
        Vector3::new(0.0, 0.0, 0.0),
        Vector3::new(10.0, 0.0, 0.0),
        Vector3::new(10.0, 5.0, 0.0),
    ]);
    polyline.common.layer = "WALLS".to_string();
    for vertex in &mut polyline.vertices {
        vertex.layer.clear(); // as read from a DWG whose vertices store no layer
    }
    let mut document = CadDocument::with_version(DxfVersion::AC1032);
    document.layers.add(cadatum_dwg::tables::Layer::new("WALLS")).unwrap();
    document.add_entity(EntityType::Polyline3D(polyline)).unwrap();
    let dxf = write_dxf(&document);

    let lines: Vec<&str> = dxf.lines().collect();
    let mut vertex_layers = Vec::new();
    let mut in_vertex = false;
    for pair in lines.chunks(2) {
        let (code, value) = (pair[0].trim(), pair.get(1).map(|v| v.trim()).unwrap_or(""));
        if code == "0" {
            in_vertex = value == "VERTEX";
        } else if in_vertex && code == "8" {
            vertex_layers.push(value.to_string());
        }
    }
    assert_eq!(vertex_layers, vec!["WALLS"; 3]);
}
