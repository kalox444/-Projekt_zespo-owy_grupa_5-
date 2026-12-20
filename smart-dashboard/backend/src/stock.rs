use crate::pobieranie_z_api;
use serde::Serialize;
use serde_json::Value;

#[derive(Serialize)]
pub struct Akcja {
    pub spolka: String,
    pub cena: String,
    pub data: String,
}

pub fn pobierz_akcje() -> Result<Vec<Akcja>, String> 
{

    let lista = [
        ("Złoto", "GC=F"),
        ("Srebro", "SI=F"),
        ("KGHM", "KGH.WA"), 
        ("Grupa Azoty", "ATT.WA"),
        ("CD Projekt", "CDR.WA"),
    ];


    let mut wyniki = Vec::new();

    for (nazwa, symbol) in lista {
        let url = format!("https://query1.finance.yahoo.com/v8/finance/chart/{symbol}?interval=1d&range=1d")
        ;
        let text = match pobieranie_z_api::pobierz_tekst(&url)
        {
            Ok(t) => t,
            Err(err) => 
            {
                eprintln!("blad pobierania ({nazwa}) - {err}");
                continue;
            }
        };

        let json: Value = match serde_json::from_str(&text) { // zamiana stringa w jsona
            Ok(v) => v,
            Err(err) => 
            { 
                eprintln!("blad json ({nazwa}) -  {err}");
                continue;
            }
        };

        let dane = &json["chart"]["result"][0]["meta"];

     
        let cena = match dane["regularMarketPrice"].as_f64()
        {
            Some(c) => c,
            None => { eprintln!("brak ceny dla {nazwa}");
                continue;
            }
        };


        let waluta = match dane["currency"].as_str() 
        {
            Some(w) => w,
            None => { eprintln!("brak waluty dla {nazwa}");
                continue;
            }
        };

        let data = match dane["regularMarketTime"].as_i64() 
        {
            Some(t) => t.to_string(),
            None => String::new(), // bo obie galezi match musza zwracac to samo.....
        };

        wyniki.push(Akcja { spolka: nazwa.to_string(), cena: format!("{cena:.2} {waluta}"), data, });
    }


    if wyniki.is_empty() {
        return Err("nie udalo sie pobrac zadnej spolki".to_string());
    }
        
    
    Ok(wyniki)
}