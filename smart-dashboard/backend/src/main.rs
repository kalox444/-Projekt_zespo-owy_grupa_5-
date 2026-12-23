


mod pobieranie_z_api;

mod weather;

mod system;

mod inpost;

mod stock;

mod calendar;

mod energa;

mod imgw;
mod smieci;




use serde::Serialize;


use tiny_http::{Server, Response, Header};

                        // biore kazde T ktore ma #[derive(Serialize)]”
// fn pakowanie_tekstu_do_json<T: Serialize>(dane: T) -> String
// {
//     match serde_json::to_string(&dane)
//     {
//         Ok(j) => j,
//         Err(blad) => 
//         {
//             eprintln!("Blad podczas pakowania do json w main -- {}", blad);
//             String::new()
//         }
//     }
// }

                    // biore kazde T ktore ma #[derive(Serialize)]” - wyniki z .rs jako result albo ok albo err, a wysyslamy json + kod hyyp 502 itd   
fn pakowanie_tekstu_do_json<T: Serialize>(wynik: Result<T, String>) -> (String, u16)
{
    match wynik
    {
        Ok(dane) => match serde_json::to_string(&dane)
        {
            Ok(j) => (j, 200),
            Err(blad) =>
            {
                eprintln!("Blad podczas pakowania do json w main -- {}", blad);
                ("blad serializacji json".to_string(), 500)
            }
        },
        Err(blad) =>
        {
            eprintln!("Blad podczas pobierania danych na main -- {}", blad);
            ("blad podczas pobierania danych".to_string(), 502)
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


        let odpowiedz = match request.url()  // reques.url() podaje sama koncowke &str /weather itd
        {
            "/" => match std::fs::read_to_string("../frontend/index.html")
            {
                Ok(index) => (index, 200),
                Err(blad) =>
                    {
                        eprintln!("Blad podczas wyczytwania index.html -- {}", blad);
                        ("brak pliku index.html".to_string(), 404)

                    }
            },



            "/weather" => pakowanie_tekstu_do_json(weather::pobierz_pogoda_meteo()),
            "/system"   => pakowanie_tekstu_do_json(Ok(system::pobierz_system())),
            "/inpost"   => pakowanie_tekstu_do_json(inpost::pobierz_inpost()),
            "/stock"    => pakowanie_tekstu_do_json(stock::pobierz_akcje()),
            "/calendar" => pakowanie_tekstu_do_json(calendar::pobierz_kalendarze()),
            "/energa"   => pakowanie_tekstu_do_json(energa::pobierz_energa()),
            "/imgw"     => pakowanie_tekstu_do_json(imgw::pobierz_imgw()),
            "/smieci"   => pakowanie_tekstu_do_json(smieci::pobierz_smieci()),


          


            "/stop" => {zatrzymanie_serwera = true;("wylaczenie serwera".to_string(), 200)},

            _ => ("Nie ma takiej strony".to_string(), 404),
            
        };

        //let _ = request.respond(odpowiedz); // wysyalnie odpowedzi do przegladarki


        let paczka_do_odeslania = if request.url() == "/"
        {
            let naglowek = Header::from_bytes("Content-Type", "text/html; charset=utf-8").unwrap();
            Response::from_data(odpowiedz.0).with_status_code(odpowiedz.1).with_header(naglowek)
        }
        else
        {
            Response::from_string(odpowiedz.0).with_status_code(odpowiedz.1) // sklejanie bo RESOPOBD to jednosc
        };

        match request.respond(paczka_do_odeslania)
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