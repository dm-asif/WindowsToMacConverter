use engine::{Job, Request, Result, dispatch, fail, response};
use serde_json::Value;
fn run() -> Result<Value> {
    let mut a = std::env::args().skip(1);
    let op = a.next().unwrap_or_default();
    let mut r = Request {
        op: op.clone(),
        ..Default::default()
    };
    match op.as_str() {
        "analyze" | "validate" | "inspect-runtime" | "estimate-storage" => {
            let p = a.next().ok_or_else(|| fail("request", "Path required."))?;
            if op == "inspect-runtime" {
                r.runtime = p.into()
            } else {
                r.input = p.into()
            }
            if op == "estimate-storage" {
                r.output = a.next().unwrap_or_else(|| ".".into()).into();
                for v in a.by_ref() {
                    match v.as_str() {
                        "--dmg" => r.dmg = true,
                        "--linked" => r.mode = engine::Mode::Linked,
                        "--personal" => r.mode = engine::Mode::Personal,
                        _ => return Err(fail("request", "Invalid option.")),
                    }
                }
            }
        }
        "build-wrapper" | "export-dmg" => {
            let p = a
                .next()
                .ok_or_else(|| fail("request", "Supply a JSON request path."))?;
            let f = engine::files::open(std::path::Path::new(&p))?;
            if f.metadata()?.len() > 65536 {
                return Err(fail("request", "Request too large."));
            }
            r = serde_json::from_reader(f)?;
            r.op = op;
        }
        "diagnostics" => {}
        _ => {
            return Err(fail(
                "request",
                "Use analyze PATH, validate PATH, inspect-runtime PATH, estimate-storage INPUT OUTPUT [--dmg] [--personal|--linked], build-wrapper JSON, export-dmg JSON, or diagnostics.",
            ));
        }
    }
    if a.next().is_some() {
        return Err(fail("request", "Unexpected arguments."));
    }
    dispatch(r, &Job::default())
}
fn main() {
    let v = response(run());
    println!("{}", serde_json::to_string_pretty(&v).unwrap());
    if v["ok"] != true {
        std::process::exit(1)
    }
}
