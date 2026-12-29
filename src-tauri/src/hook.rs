//! A tiny local-only web hook so builds can tell Anton how they went:
//!
//!   curl -X POST http://127.0.0.1:47823/build/pass
//!   curl -X POST http://127.0.0.1:47823/build/fail
//!
//! It listens on 127.0.0.1 only, so nothing outside this PC can reach it,
//! and it accepts nothing but these three fixed paths.

use crate::Event;
use std::sync::mpsc::Sender;
use std::thread;

pub const PORT: u16 = 47823;

pub fn start(tx: Sender<Event>) {
    thread::spawn(move || {
        let Ok(server) = tiny_http::Server::http(("127.0.0.1", PORT)) else {
            eprintln!("Anton: port {PORT} is busy, build hook is off");
            return;
        };
        for req in server.incoming_requests() {
            let event = if *req.method() == tiny_http::Method::Post {
                match req.url().trim_end_matches('/') {
                    "/build/start" | "/start" => Some(Event::BuildStart),
                    "/build/pass" | "/pass" => Some(Event::BuildPass),
                    "/build/fail" | "/fail" => Some(Event::BuildFail),
                    _ => None,
                }
            } else {
                None
            };
            let status = if let Some(e) = event {
                let _ = tx.send(e);
                200
            } else {
                404
            };
            let body = if status == 200 { "ok\n" } else { "not found\n" };
            let _ = req.respond(tiny_http::Response::from_string(body).with_status_code(status));
        }
    });
}
