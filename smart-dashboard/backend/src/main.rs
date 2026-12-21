


mod pobieranie_z_api;

mod weather;

mod system;

mod inpost;

mod stock;

mod calendar;

mod energa;

mod imgw;


use tiny_http::{Server, Response};

fn main()
{
    let server = match Server::http("0.0.0.0:9999")
    {
        Ok(s) => s,
        Err(blad) => { eprintln!("Blad podczas odpalania serwera - {}", blad); std::process::exit(1); }
    };


    for request in server.incoming_requests() 
    {
        println!("zapytanie do linku - {}", request.url)
    }

    println!("Serwer dziala na 127.0.0.1");
}