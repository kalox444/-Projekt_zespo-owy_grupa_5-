use crate::pobieranie_z_api;
use serde::Serialize;
use serde_json::Value;

#[derive(Serialize)]
pub struct Wylaczenie 
{
    pub data: String,
    pub tresc: String,
}

pub fn pobierz_energa() -> Result<Vec<Wylaczenie>, String> {
    let url = "https://energa-operator.pl/__system/api/document/EXTERNAL_DOCUMENT-305647";

    let text = match pobieranie_z_api::pobierz_tekst(url) 
    {
        Ok(t) => t,
        Err(err) => return Err(err),
    };

    let json: Value = match serde_json::from_str(&text) 
    {
        Ok(j) => j,
        Err(err) => return Err(format!("blad json energa: {err}")),
    };

    let lista = match json["document"]["payload"]["shutdowns"].as_array()
    {
        Some(l) => l,
        None => return Err("brak 'shutdowns' w json".to_string()),
    };

    let mut pasujace = Vec::new();

    for wpis in lista 
    {
        let opis = match wpis["message"].as_str() 
        {
            Some(m) => m,
            None => continue,
        };

        let start = match wpis["startDate"].as_str() 
        {
            Some(s) => s,
            None => continue,
        };

        let w_zukowie = opis.contains("Żukowo") || opis.contains("Żukowie");
        let moja_ulica = opis.contains("Mickiewicz") || opis.contains("Broniewskiego");

        if !(w_zukowie && moja_ulica) {
            continue;
        }

        pasujace.push((start, opis));
    }

    pasujace.sort(); 

    pasujace.truncate(10);

    let mut wyniki = Vec::new();

    for (start, opis) in pasujace 
    {
        wyniki.push(Wylaczenie
        {
            data: start.to_string(),
            tresc: opis.to_string(),

        });
    }
    Ok(wyniki)
}
   