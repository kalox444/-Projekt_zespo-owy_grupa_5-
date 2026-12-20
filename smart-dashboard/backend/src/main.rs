mod pobieranie_z_api;
mod weather;
mod system;
mod inpost;
mod stock;
mod calendar;
mod energa;
mod imgw;

use serde::Serialize; // do json
use tiny_http::{Server, Response, StatusCode, Header};

fn pakowanie_struktury_do_json<T: Serialize>(dane: T) -> String { // cokolwiek T co ma naklejke serialize bierzemy i przyjmujemy jako "dane"
    match serde_json::to_string(&dane) {
        Ok(tekst) => tekst,
        Err(blad) => format!("Blad podczas parsowania strukry na json w main.rs -- {}", blad),
    }
}

fn main() {
    let server = match Server::http("0.0.0.0:9999") {
        Ok(dziala) => dziala,
        Err(blad) => {
            eprintln!("blad podczas uruchamiania serwera {}", blad);
            std::process::exit(1);
        }
    };

    println!("serwer dziala na http://127.0.0.1:9999");

    for req in server.incoming_requests() {
        let (status, odpowiedz) = match req.url() {
            "/" => (200, include_str!("../index.html").to_string()),

            "/system" => (200, pakowanie_struktury_do_json(system::pobierz_system())),

            "/weather" => match weather::pobierz_pogoda_meteo() {
                Ok(struktura) => (200, pakowanie_struktury_do_json(struktura)),
                Err(blad) => {
                    eprintln!("Blad w /weather: {}", blad);
                    (502, "blad pobierania pogody".to_string())
                }
            },

            "/inpost" => match inpost::pobierz_inpost() {
                Ok(struktura) => (200, pakowanie_struktury_do_json(struktura)),
                Err(blad) => {
                    eprintln!("Blad w /inpost: {}", blad);
                    (502, "blad pobierania inpost".to_string())
                }
            },

            "/stock" => match stock::pobierz_akcje() {
                Ok(struktura) => (200, pakowanie_struktury_do_json(struktura)),
                Err(blad) => {
                    eprintln!("Blad w /stock: {}", blad);
                    (502, "blad pobierania akcji".to_string())
                }
            },

            "/calendar" => match calendar::pobierz_kalendarze() {
                Ok(struktura) => (200, pakowanie_struktury_do_json(struktura)),
                Err(blad) => {
                    eprintln!("Blad w /calendar: {}", blad);
                    (502, "blad pobierania kalendarza".to_string())
                }
            },

            "/energa" => match energa::pobierz_energa() {
                Ok(struktura) => (200, pakowanie_struktury_do_json(struktura)),
                Err(blad) => {
                    eprintln!("Blad w /energa: {}", blad);
                    (502, "blad pobierania energi".to_string())
                }
            },

            "/imgw" => match imgw::pobierz_imgw() {
                Ok(struktura) => (200, pakowanie_struktury_do_json(struktura)),
                Err(blad) => {
                    eprintln!("Blad w /imgw: {}", blad);
                    (502, "blad pobierania imgw".to_string())
                }
            },

            _ => (404, "404 - nie ma takiej strony".to_string()),
        };

        if req.url() == "/" {
            let header = Header::from_bytes(&b"Content-Type"[..], &b"text/html; charset=utf-8"[..]).unwrap();
            let _ = req.respond(
                Response::from_data(odpowiedz.into_bytes())
                    .with_status_code(StatusCode(status))
                    .with_header(header),
            );
        } else {
            let _ = req.respond(
                Response::from_string(odpowiedz).with_status_code(StatusCode(status)),
            );
        }
    }
}