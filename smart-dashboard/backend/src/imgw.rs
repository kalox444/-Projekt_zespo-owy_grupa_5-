use crate::pobieranie_z_api;
use serde::Serialize;
use serde_json::Value;

#[derive(Serialize)]
pub struct Ostrzezenie 
{
    pub zdarzenie: String,
    pub stopien: String,
    pub od_kiedy: String,
    pub do_kiedy: String,
    pub tresc: String,
}

pub fn pobierz_imgw() -> Result<Vec<Ostrzezenie>, String> 
{
    let url = "https://danepubliczne.imgw.pl/api/data/warningsmeteo";

    let text = match pobieranie_z_api::pobierz_tekst(url) 
    {
        Ok(t) => t,
        Err(err) => return Err(err),
    };

    let json: Value = match serde_json::from_str(&text) 
    {
        Ok(j) => j,
        Err(err) => return Err(format!("blad json imgw: {err}")),
    };


    let lista = match json.as_array() 
    {
        Some(l) => l,
        None => return Err("brak danych imgw w json".to_string()),
    };

    let mut wyniki = Vec::new();

    for wpis in lista {
        let teryty = match wpis["teryt"].as_array() 
        {
            Some(t) => t,
            None => continue,
        };

        let mut dotyczy_mojego_terenu = false;

        for kod in teryty 
        {
            let k = match kod.as_str() 
            {
                Some(s) => s,
                None => continue,
            };

            if k.starts_with("22") 
            {
                dotyczy_mojego_terenu = true;
                break;
            }
        }

        if !dotyczy_mojego_terenu 
        {
            continue;
        }

        let zdarzenie = wpis["nazwa_zdarzenia"].as_str().unwrap_or("").to_string();
        let stopien = wpis["stopien"].as_str().unwrap_or("").to_string();
        let od_kiedy = wpis["obowiazuje_od"].as_str().unwrap_or("").to_string();
        let do_kiedy = wpis["obowiazuje_do"].as_str().unwrap_or("").to_string();
        let tresc = wpis["tresc"].as_str().unwrap_or("").to_string();

        wyniki.push(Ostrzezenie 
        {
            zdarzenie,
            stopien,
            od_kiedy,
            do_kiedy,
            tresc,
        });
    }

    Ok(wyniki)
}