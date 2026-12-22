


mod pobieranie_z_api;

mod weather;

mod system;

mod inpost;

mod stock;

mod calendar;

mod energa;

mod imgw;

use serde::Serialize;


use tiny_http::{Server, Response};

                        // biore kazde T ktore ma #[derive(Serialize)]”
fn pakowanie_tekstu_do_json<T: Serialize>(dane: T) -> String
{
    match serde_json::to_string(&dane)
    {
        Ok(j) => j,
        Err(blad) => 
        {
            eprintln!("Blad podczas pakowania do json w main -- {}", blad);
            String::new()
        }
    }
}

fn main()
{

    let mut zatrzymanie_serwera = false;

    let server = match Server::http("0.0.0.0:9999")
    {
        Ok(s) => s,
        Err(blad) => { eprintln!("Blad podczas odpalania serwera - {}", blad); std::process::exit(1); }
    };

    println!("Serwer dziala na 127.0.0.1:9999");

    loop 
    {
        let request = match server.recv() // sluchamy zapytan
        {
            Ok(r) => r,
            Err(blad) => {eprintln!("Podczas odbierania request byl blad - {}", blad); break}
        };


        let odpowiedz = match request.url() 
        {
            "/" => Response::from_string("Strona glowna dziala!"),



            "/weather" => match weather::pobierz_pogoda_meteo()
            {
                Ok(dane) =>
                {
                    let json = pakowanie_tekstu_do_json(dane);
                    Response::from_string(json)
                },
                Err(blad) =>
                {
                    eprintln!("Blad w /weather na main -- {}", blad);
                    Response::from_string("blad podczas pobierania pogody").with_status_code(502)
                }
            }










            "/stop" => {zatrzymanie_serwera = true; Response::from_string("wylaczenie serwera")},
            _ => Response::from_string("Nie ma takiej strony").with_status_code(404),
            
        };

        //let _ = request.respond(odpowiedz); // wysyalnie odpowedzi do przegladarki


        match request.respond(odpowiedz)
        {
            Ok(()) => {}, // mozna tez Ok(_) => {},
            Err(blad) => eprintln!("Blad wysylania odpowiedzi do html -- {}", blad),
        }



        if zatrzymanie_serwera == true
        {
            break;
        }
    }

   

}