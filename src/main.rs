use std::io::{Read, Write};
use std::net::TcpListener;
use ara2031::grafico::chart_svg;
use ara2031::nucleo::{analyze, demo, Result};
use ara2031::web::PAGE;

const PORT: u16 = 20310;
const VERSION: &str = "1.0.0";

fn print_result(title: &str, r: &Result) {
    println!("ARA 2031 — Sidewalk Delivery Robot Planner ({title}, 2026-12-18)");
    for it in &r.items {
        println!("- {:<28} score {:6.2}  {:<8} {}", it.name, it.score, it.status, it.detail);
    }
    let parts: Vec<String> = r.metrics.iter().map(|(k, v)| format!("{k}={v:.2}")).collect();
    println!("metrics: {}", parts.join(" · "));
    for n in &r.notes { println!("note: {n}"); }
}

fn respond(stream: &mut std::net::TcpStream, code: u16, ctype: &str, body: &str) {
    let status = match code { 200 => "200 OK", 400 => "400 Bad Request", _ => "404 Not Found" };
    let _ = write!(stream, "HTTP/1.1 {status}\r\nContent-Type: {ctype}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}", body.len());
}

fn serve() -> std::io::Result<()> {
    let listener = TcpListener::bind(("127.0.0.1", PORT))?;
    println!("ARA 2031 — Sidewalk Delivery Robot Planner at http://127.0.0.1:{PORT} (local only)");
    for stream in listener.incoming() {
        let mut stream = match stream { Ok(s) => s, Err(_) => continue };
        let mut buf = vec![0u8; 65536];
        let n = stream.read(&mut buf).unwrap_or(0);
        let req = String::from_utf8_lossy(&buf[..n]).to_string();
        let mut parts = req.split_whitespace();
        let method = parts.next().unwrap_or("");
        let path = parts.next().unwrap_or("/");
        let body = req.split("\r\n\r\n").nth(1).unwrap_or("");
        match (method, path) {
            ("GET", "/") => respond(&mut stream, 200, "text/html; charset=utf-8", PAGE),
            ("GET", "/api/health") => respond(&mut stream, 200, "application/json",
                "{\"ok\":true,\"agente\":\"ara2031\",\"porta\":20310}"),
            ("GET", "/api/demo") => respond(&mut stream, 200, "application/json", &demo().to_json()),
            ("POST", "/api/plan") => match analyze(body) {
                Ok(r) => respond(&mut stream, 200, "application/json", &r.to_json()),
                Err(e) => respond(&mut stream, 400, "application/json",
                    &format!("{{\"ok\":false,\"error\":\"{}\"}}", ara2031::json::escape(&e))),
            },
            _ => respond(&mut stream, 404, "application/json", "{\"ok\":false,\"error\":\"not found\"}"),
        }
    }
    Ok(())
}

fn main() {
    let raw: Vec<String> = std::env::args().skip(1).collect();
    let mut args: Vec<String> = Vec::new();
    let mut i = 0;
    while i < raw.len() {
        if raw[i] == "--lang" && i + 1 < raw.len() { i += 2; continue; }
        args.push(raw[i].clone());
        i += 1;
    }
    let cmd = args.first().map(|s| s.as_str()).unwrap_or("");
    let result: std::result::Result<(), String> = match cmd {
        "--version" | "version" => { println!("ara2031 {VERSION}"); Ok(()) }
        "demo" => { print_result("demo", &demo()); Ok(()) }
        "plan" => match args.get(1) {
            Some(path) => std::fs::read_to_string(path).map_err(|e| e.to_string())
                .and_then(|text| analyze(&text))
                .map(|r| println!("{}", r.to_json())),
            None => Err("usage: ara2031 plan <file.json>".into()),
        },
        "grafico" => {
            let svg = chart_svg(&demo());
            match args.get(1) {
                Some(path) => std::fs::write(path, svg).map(|_| println!("wrote {path}")).map_err(|e| e.to_string()),
                None => { print!("{svg}"); Ok(()) }
            }
        }
        "serve" => serve().map_err(|e| e.to_string()),
        _ => {
            eprintln!("usage: ara2031 demo|plan <file.json>|grafico [path]|serve|--version [--lang en|pt|es]");
            std::process::exit(2);
        }
    };
    if let Err(e) = result {
        eprintln!("{e}");
        std::process::exit(1);
    }
}
