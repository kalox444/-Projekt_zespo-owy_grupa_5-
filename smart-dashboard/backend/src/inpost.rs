use serde::{Deserialize, Serialize};
use crate::pobieranie_z_api;

#[derive(Deserialize)]
struct ApiResponse {
    current: Aktualne,
}

#[derive(Deserialize)]
struct Aktualne {
    values: Vec<Czujnik>,
}

#[derive(Deserialize)]
struct Czujnik {
    name: String,
    value: Option<f64>,
}

#[derive(Serialize)]
pub struct InpostDoJson {
    pub temp: Option<f64>,
    pub wilgotnosc: Option<f64>,
    pub cisnienie: Option<f64>,
    pub pm25: Option<f64>,
    pub pm10: Option<f64>,
}

pub fn pobierz_inpost() -> Result<InpostDoJson, String> {
    let url = "https://api-pl-points.easypack24.net/v1/points/ZUK03M/air-sensors";

    let text = match pobieranie_z_api::pobierz_tekst(url) {
        Ok(t) => t,
        Err(err) => return Err(err),
    };

    let dane: ApiResponse = match serde_json::from_str(&text) {
        Ok(parsed) => parsed,
        Err(err) => return Err(format!("blad json inpost: {err}")),
    };

    let mut temp = None;
    let mut wilgotnosc = None;
    let mut cisnienie = None;
    let mut pm25 = None;
    let mut pm10 = None;

    for czujnik in dane.current.values {
        match czujnik.name.as_str() {
            "TEMPERATURE" => temp = czujnik.value,
            "HUMIDITY" => wilgotnosc = czujnik.value,
            "PRESSURE" => cisnienie = czujnik.value,
            "PM25" => pm25 = czujnik.value,
            "PM10" => pm10 = czujnik.value,
            _ => {}
        }
    }

    Ok(InpostDoJson {
        temp,
        wilgotnosc,
        cisnienie,
        pm25,
        pm10,
    })
}