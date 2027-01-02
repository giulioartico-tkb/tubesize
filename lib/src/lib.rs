use acadrust::{DxfReader, DwgWriter};
use acadrust::types::DxfVersion;
use std::io::Cursor;

pub fn convert(dxf: &[u8], ver: u32) -> Result<Vec<u8>, String> { convert_u(dxf, ver, -1) }
pub fn convert_u(dxf: &[u8], ver: u32, units: i16) -> Result<Vec<u8>, String> {
    let mut doc = DxfReader::from_reader(Cursor::new(dxf.to_vec())).map_err(|e| e.to_string())?
        .read().map_err(|e| e.to_string())?;
    doc.version = match ver { 2000 => DxfVersion::AC1015, 2004 => DxfVersion::AC1018, 2007 => DxfVersion::AC1021, 2010 => DxfVersion::AC1024, 2013 => DxfVersion::AC1027, _ => DxfVersion::AC1032 };
    if units >= 0 { doc.header.insertion_units = units; }
    // fondi delle etichette: riempimento trasparente al 50%
    for e in doc.entities_mut() { let c = e.common_mut(); if c.layer.ends_with("FONDO") { c.transparency = acadrust::types::Transparency::from_percent_points(50.0); } }
    DwgWriter::write_to_vec(&doc).map_err(|e| e.to_string())
}

use wasm_bindgen::prelude::*;
/// DXF (testo) -> DWG. ver: 2000/2004/2007/2010/2013/2018
#[wasm_bindgen]
pub fn dxf2dwg(dxf: &[u8], ver: u32, units: i16) -> Result<Vec<u8>, JsError> {
    convert_u(dxf, ver, units).map_err(|e| JsError::new(&e))
}
