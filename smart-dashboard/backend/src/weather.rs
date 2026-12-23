use crate::pobieranie_z_api;
use serde::Serialize;
use serde_json::Value;

#[derive(Serialize)]
pub struct PogodaDoJson
{
    pub temp: i32,
    pub cisnienie: i32,
    pub godzina: String,
}

pub fn pobierz_pogoda_meteo() -> Result<PogodaDoJson, String>
{
    let url = "https://api.open-meteo.com/v1/forecast?latitude=54.341&longitude=18.362&current=temperature_2m,surface_pressure&timezone=Europe%2FWarsaw";

    let text = match pobieranie_z_api::pobierz_tekst(url)
    {
        Ok(t) => t,
        Err(err) => return Err(err),
    };

    let json: Value = match serde_json::from_str(&text)
    {
        Ok(v) => v,
        Err(err) => return Err(format!("blad json meteo: {err}")),
    };

    let temp_raw = match json["current"]["temperature_2m"].as_f64()
    {
        Some(t) => t,
        None => return Err("brak temp w json meteo".to_string()),
    };

    let cisnienie_raw = match json["current"]["surface_pressure"].as_f64()
    {
        Some(c) => c,
        None => return Err("brak cisnienia w json meteo".to_string()),
    };

    let czas = match json["current"]["time"].as_str()
    {
        Some(c) => c,
        None => return Err("brak czasu w json meteo".to_string()),
    };

    let temp = temp_raw.round() as i32;
    
    let cisnienie = cisnienie_raw.round() as i32;

    let godzina = match czas.split_once('T')
    {
        Some((_, po_t)) => po_t.to_string(),
        None => return Err(format!("zly format czasu: {czas}")),
    };

    Ok(PogodaDoJson
    {
        temp,
        cisnienie,
        godzina,
    })
}