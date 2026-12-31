// Process adapter for the public CatCursor asset/engine specification v1.0.
// It only evaluates the caller's pack. Goldens and native reference code are
// deliberately excluded. The desktop host's entry point remains unchanged.
#![allow(dead_code, unused_imports)]

#[path = "../m2/mod.rs"]
mod m2;
use m2::{pack, eval, render as m2_render, bench};

// Direct2D and the existing Rust vector drawing engine are available only as
// native components; the cross-stack adapter remains free of the Win32 host.
#[cfg(windows)] #[path = "../d2d.rs"] mod d2d;
#[path = "../draw_sink.rs"] mod draw_sink;
#[path = "../pose.rs"] mod pose;
#[path = "../rig_engine.rs"] mod rig_engine;
#[path = "../rig_draw.rs"] mod rig_draw;
#[path = "../standard_paint.rs"] mod standard_paint;
#[path = "../animals_gen.rs"] mod animals_gen;
#[path = "../animal_hooks.rs"] mod animal_hooks;
#[path = "../species_hooks.rs"] mod species_hooks;
#[path = "../panda_hooks.rs"] mod panda_hooks;
#[path = "../dog_exact.rs"] mod dog_exact;
#[path = "../retriever_exact.rs"] mod retriever_exact;
#[path = "../small_exact.rs"] mod small_exact;
#[path = "../new_cats.rs"] mod new_cats;
#[path = "../clip_index.rs"] mod clip_index;
#[path = "../rig_render.rs"] mod rig_render;
#[path = "../render.rs"] mod render;
#[path = "../yarn_draw.rs"] mod yarn_draw;

use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{io::{self, Read, Write}, path::Path};

const CLI_VERSION: &str = "0.8.0-m2.1";
const PROTOCOL_VERSION: u64 = 1;
const FORMAT_MAJOR: u64 = 1;
const FORMAT_MINOR: u64 = 0;
const MAX_RENDER_SIDE: u64 = 2048;

#[derive(Debug)]
struct AdapterError {
    code: i32,
    kind: &'static str,
    message: String,
}
impl AdapterError {
    fn usage(message: impl Into<String>) -> Self {
        Self { code: 2, kind: "protocol_error", message: message.into() }
    }
    fn failure(message: impl Into<String>) -> Self {
        Self { code: 0, kind: "evaluation_failed", message: message.into() }
    }
    fn unsupported(message: impl Into<String>) -> Self {
        Self { code: 3, kind: "unsupported", message: message.into() }
    }
    fn response(&self, command: &str) -> Value {
        json!({
            "protocolVersion": PROTOCOL_VERSION,
            "command": command,
            "ok": false,
            "error": self.message,
            "errorCode": self.kind,
        })
    }
}

fn engine() -> Value {
    json!({"name":"catcursor-rust-m2","version":CLI_VERSION,"stack":"rust"})
}

fn capabilities_from(disabled: &str, supported: Vec<String>) -> Vec<String> {
    // Network/protocol capability identities are case-sensitive strings.
    let disabled: std::collections::HashSet<&str> =
        disabled.split(',').map(str::trim).filter(|v| !v.is_empty()).collect();
    let mut seen = std::collections::HashSet::new();
    supported.into_iter()
        .filter(|v| !disabled.contains(v.as_str()) && seen.insert(v.clone()))
        .collect()
}

fn capabilities() -> Vec<String> {
    let disabled = std::env::var("CC_PROTOCOL_DISABLE_CAPABILITIES").unwrap_or_default();
    capabilities_from(&disabled, m2_render::supported_capabilities())
}

fn caps_response(caps: &[String]) -> Value {
    json!({
        "protocolVersion": PROTOCOL_VERSION,
        "command":"capabilities",
        "engine": engine(),
        "environment":{"dpi":96,"dpiScale":1},
        "formatVersion":{"major":FORMAT_MAJOR,"minor":FORMAT_MINOR,"supportedMajors":[FORMAT_MAJOR]},
        "capabilities": caps
    })
}

// JSON's integer type is defined by the mathematical value, not whether
// its token uses a decimal point. Keep arbitrary fractional/negative values
// rejected, including protocolVersion 1.5 or dimensions 600.1.
fn json_integer(v: &Value) -> Option<u64> {
    v.as_u64().or_else(|| {
        let n = v.as_f64()?;
        (n >= 0.0 && n <= 9_007_199_254_740_992.0 && n.fract() == 0.0)
            .then_some(n as u64)
    })
}

struct Envelope<'a> {
    request: &'a Value,
    pack_path: &'a Path,
    out_path: Option<&'a Path>,
}

fn parse_envelope<'a>(command: &str, value: &'a Value) -> Result<Envelope<'a>, AdapterError> {
    let obj = value.as_object().ok_or_else(|| AdapterError::usage("expected JSON object envelope"))?;
    // Official spec v1 uses both envelope fields. The upstream v1 bench-gate.cjs
    // passes only packPath/request; accept that exact omission for bench while
    // rejecting incorrect supplied values. L1/L2 use the strict v1 envelope.
    let legacy_bench = command == "bench" &&
        !obj.contains_key("protocolVersion") && !obj.contains_key("command");
    if !legacy_bench {
        if obj.get("protocolVersion").and_then(json_integer) != Some(PROTOCOL_VERSION) {
            return Err(AdapterError::usage("expected protocolVersion 1"));
        }
        if obj.get("command").and_then(Value::as_str) != Some(command) {
            return Err(AdapterError::usage("envelope command must equal CLI command"));
        }
    }
    let request = obj.get("request").filter(|v| v.is_object())
        .ok_or_else(|| AdapterError::usage("missing object request"))?;
    let pack_path = obj.get("packPath").and_then(Value::as_str)
        .filter(|v| !v.is_empty())
        .map(Path::new)
        .ok_or_else(|| AdapterError::usage("missing packPath"))?;
    let out_path = if command == "render" {
        Some(obj.get("outPath").and_then(Value::as_str).filter(|v| !v.is_empty())
            .map(Path::new).ok_or_else(|| AdapterError::usage("missing outPath"))?)
    } else {
        None
    };
    Ok(Envelope { request, pack_path, out_path })
}

fn dimension(req: &Value, name: &str) -> Result<u64, AdapterError> {
    let n = match req.get(name) {
        None => 600,
        Some(n) => json_integer(n).ok_or_else(|| AdapterError::failure(format!("invalid render {name}")))?,
    };
    if n == 0 || n > MAX_RENDER_SIDE {
        return Err(AdapterError::failure(format!("invalid render {name}: expected 1..={MAX_RENDER_SIDE}")));
    }
    Ok(n)
}

fn success(command: &str, result: Value, skipped: Vec<String>, warnings: Vec<Value>) -> Value {
    json!({
        "protocolVersion": PROTOCOL_VERSION, "command":command, "ok":true,
        "result":result, "skippedCapabilities":skipped, "warnings":warnings
    })
}

fn sha256(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

fn validate_rgba(pixels: &[u8], width: u64, height: u64) -> Result<(), AdapterError> {
    let expected = usize::try_from(width.checked_mul(height).and_then(|n| n.checked_mul(4))
        .ok_or_else(|| AdapterError::failure("raster size overflow"))?)
        .map_err(|_| AdapterError::failure("raster size overflow"))?;
    if pixels.len() != expected {
        return Err(AdapterError::failure(format!(
            "renderer returned {} bytes, expected {expected}", pixels.len())));
    }
    // This verifies premultiplication without mutating any pixels and makes
    // malformed raster output a structured failure, not a fake L2 success.
    if let Some((idx, _)) = pixels.chunks_exact(4).enumerate().find(|(_, p)|
        p[0] > p[3] || p[1] > p[3] || p[2] > p[3]) {
        return Err(AdapterError::failure(format!("invalid premultiplied RGBA at pixel {idx}")));
    }
    Ok(())
}

fn run_data(command: &str, value: &Value, caps: &[String]) -> Result<Value, AdapterError> {
    let envelope = parse_envelope(command, value)?;
    if command == "render" && !cfg!(windows) {
        // The spec requires this exact platform distinction. Do not emulate
        // Direct2D or create empty placeholder files on non-Windows hosts.
        return Err(AdapterError::unsupported("Direct2D software raster output requires Windows"));
    }
    let raster_dimensions = if command == "render" {
        Some((dimension(envelope.request, "width")?, dimension(envelope.request, "height")?))
    } else {
        None
    };
    let bytes = std::fs::read(envelope.pack_path).map_err(|e|
        AdapterError::failure(format!("cannot read pack {}: {e}", envelope.pack_path.display())))?;
    let pack = pack::Pack::parse(&bytes).map_err(AdapterError::failure)?;
    match command {
        "eval" => {
            let ev = eval::evaluate(&pack, envelope.request, caps).map_err(AdapterError::failure)?;
            Ok(success(command, ev.result, ev.skipped_capabilities, ev.warnings))
        }
        "render" => {
            #[cfg(windows)] {
                let (width, height) = raster_dimensions.expect("render dimensions were validated");
                let ev = eval::evaluate(&pack, envelope.request, caps).map_err(AdapterError::failure)?;
                let pixels = m2_render::render(&pack, envelope.request, &ev, caps)
                    .map_err(AdapterError::failure)?;
                validate_rgba(&pixels, width, height)?;
                let out_path = envelope.out_path.expect("render outPath was validated");
                // Official runner always supplies a new file. Preserve the
                // earlier skeleton's overwrite guard so bad requests cannot
                // corrupt the input pack or an existing image.
                let mut output = std::fs::OpenOptions::new().write(true).create_new(true)
                    .open(out_path).map_err(|e| AdapterError::failure(format!(
                        "cannot create output image {}: {e}", out_path.display())))?;
                if let Err(e) = output.write_all(&pixels).and_then(|_| output.flush()) {
                    drop(output);
                    let _ = std::fs::remove_file(out_path);
                    return Err(AdapterError::failure(format!("cannot write output image: {e}")));
                }
                Ok(success(command, json!({
                    "width":width, "height":height, "format":"rgba8-premul",
                    "bytes":pixels.len(), "sha256":sha256(&pixels)
                }), ev.skipped_capabilities, ev.warnings))
            }
            #[cfg(not(windows))]
            Err(AdapterError::unsupported("Direct2D software raster output requires Windows"))
        }
        "bench" => {
            let result = bench::run(&pack, envelope.request, |r|
                eval::evaluate(&pack, r, caps).map(|e| { std::hint::black_box(e); () })
            ).map_err(AdapterError::failure)?;
            Ok(success(command, result, vec![], vec![]))
        }
        _ => Err(AdapterError::unsupported(format!("unsupported command {command:?}"))),
    }
}

fn emit(value: &Value) -> io::Result<()> {
    let stdout = io::stdout();
    let mut out = stdout.lock();
    serde_json::to_writer(&mut out, value)?;
    out.write_all(b"\n")?;
    out.flush()
}

fn main() -> std::process::ExitCode {
    let args: Vec<String> = std::env::args().collect();
    let command = args.get(1).map(String::as_str).unwrap_or("");
    if args.len() != 2 {
        eprintln!("usage: ccpack-adapter <capabilities|eval|render|bench>");
        return std::process::ExitCode::from(2);
    }
    let result = if command == "capabilities" {
        Ok(caps_response(&capabilities()))
    } else if matches!(command, "eval" | "render" | "bench") {
        let mut input = String::new();
        io::stdin().lock().read_to_string(&mut input)
            .map_err(|e| AdapterError::usage(format!("cannot read stdin: {e}")))
            .and_then(|_| serde_json::from_str::<Value>(&input)
                .map_err(|e| AdapterError::usage(format!("invalid JSON: {e}"))))
            .and_then(|value| run_data(command, &value, &capabilities()))
    } else {
        Err(AdapterError::unsupported(format!("unsupported command {command:?}")))
    };
    let (value, code) = match result {
        Ok(value) => (value, 0),
        Err(err) => (err.response(command), err.code),
    };
    match emit(&value) {
        Ok(()) => std::process::ExitCode::from(code as u8),
        Err(e) => {
            eprintln!("cannot write adapter response: {e}");
            std::process::ExitCode::from(2)
        }
    }
}

#[cfg(test)]
mod protocol_tests {
    use super::*;

    #[test]
    fn protocol_shape() {
        let ok = json!({"protocolVersion":1,"command":"eval","packPath":"a.ccpack","request":{}});
        assert!(parse_envelope("eval", &ok).is_ok());
        let decimal = json!({"protocolVersion":1.0,"command":"eval","packPath":"a.ccpack","request":{}});
        assert!(parse_envelope("eval", &decimal).is_ok());
        for bad in [
            json!({}),
            json!({"protocolVersion":2,"command":"eval","packPath":"a","request":{}}),
            json!({"protocolVersion":1,"command":"render","packPath":"a","request":{}}),
            json!({"protocolVersion":1,"command":"eval","packPath":null,"request":{}}),
            json!({"protocolVersion":1,"command":"eval","packPath":"a","request":null}),
            json!({"protocolVersion":1,"command":"eval","packPath":"a"}),
        ] { assert_eq!(parse_envelope("eval", &bad).err().unwrap().code, 2); }
        let render = json!({"protocolVersion":1,"command":"render","packPath":"a","request":{}});
        assert!(parse_envelope("render", &render).is_err());
    }

    #[test]
    fn historical_bench_gate_envelope_only() {
        let legacy = json!({"packPath":"a.ccpack","request":{"iterations":60}});
        assert!(parse_envelope("bench", &legacy).is_ok());
        assert!(parse_envelope("eval", &legacy).is_err());
        let wrong_version = json!({"protocolVersion":2,"packPath":"a.ccpack","request":{}});
        assert!(parse_envelope("bench", &wrong_version).is_err());
    }

    #[test]
    fn capability_disabled_and_duplicates() {
        let filtered = capabilities_from("cc.raster.a.v1, cc.raster.unknown.v1,",
            vec!["cc.raster.a.v1".into(), "cc.raster.b.v1".into(), "cc.raster.b.v1".into()]);
        assert_eq!(filtered, vec!["cc.raster.b.v1"]);
        let v = caps_response(&filtered);
        assert_eq!(v["protocolVersion"], 1);
        assert_eq!(v["formatVersion"]["major"], 1);
        assert_eq!(v["capabilities"], json!(filtered));
    }

    #[test]
    fn dimensions_and_raw_pixel_contract() {
        assert_eq!(dimension(&json!({}), "width").unwrap(), 600);
        assert_eq!(dimension(&json!({"width":600.0}), "width").unwrap(), 600);
        for v in [json!(0), json!(-1), json!(2049), json!("600"), json!(0.5)] {
            assert!(dimension(&json!({"width":v}), "width").is_err());
        }
        assert!(validate_rgba(&[1,2,3,3],1,1).is_ok());
        assert!(validate_rgba(&[1,0,0,0],1,1).is_err());
        assert!(validate_rgba(&[0,0,0],1,1).is_err());
        assert!(validate_rgba(&[0,0,0,0],1,1).is_ok());
        assert_eq!(sha256(&[]),"e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855");
    }

    #[cfg(not(windows))]
    #[test]
    fn linux_render_reports_unsupported_before_loading_or_writing() {
        let input = json!({"protocolVersion":1,"command":"render","packPath":"__missing__.ccpack",
            "outPath":"__not_written__.rgba","request":{}});
        let error = run_data("render",&input,&[]).unwrap_err();
        assert_eq!(error.code,3);
        assert_eq!(error.response("render")["errorCode"],"unsupported");
    }
}
