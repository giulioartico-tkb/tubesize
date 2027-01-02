# Convertitore DXF → DWG

`dwg.js` e `dwg.wasm` convertono nel browser il DXF generato da tubesize in DWG (AutoCAD 2010, 2013, 2018).
Sono compilati dalla libreria [acadrust](https://github.com/hakanaktt/acadrust) 0.7.0 (licenza MPL-2.0, sorgente non modificato)
con un piccolo wrapper wasm-bindgen: `dxf2dwg(dxf, versione, unità)`.
