use serde::Serialize;
use crate::pobieranie_z_api;
use serde_json::Value;

#[derive(Serialize)]
pub struct InpostDoJson {
    pub temp: Option<f64>,
    pub wilgotnosc: Option<f64>,
    pub cisnienie: Option<f64>,
    pub pm25: Option<f64>,
    pub pm10: Option<f64>,
    pub godzina: Option<String>,
}







pub fn pobierz_inpost() -> Result<InpostDoJson, String> {
    let url = "https://api-pl-points.easypack24.net/v1/points/ZUK03M/air-sensors";

    let text = match pobieranie_z_api::pobierz_tekst(url) {
        Ok(t) => t,
        Err(err) => return Err(err),
    };

    let json: Value = match serde_json::from_str(&text) {
        Ok(v) => v,
        Err(err) => return Err(format!("blad json inpost: {err}")),
    };

    let pm25 = json["current"]["values"][1]["value"].as_f64();
    let pm10 = json["current"]["values"][2]["value"].as_f64();
    let cisnienie = json["current"]["values"][3]["value"].as_f64();
    let wilgotnosc = json["current"]["values"][4]["value"].as_f64();
    let temp = json["current"]["values"][5]["value"].as_f64();

    let godzina = match json["current"]["tillDateTime"].as_str()  // serde wypluwa option
    {
        Some(g) => Some(String::from(g)),
        None => None,
    };

    Ok(InpostDoJson {
        temp,
        wilgotnosc,
        cisnienie,
        pm25,
        pm10,
        godzina
        }
    )
}