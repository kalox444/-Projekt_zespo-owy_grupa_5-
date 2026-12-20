use crate::pobieranie_z_api;
use serde::Serialize;

#[derive(Serialize)] // wzor do wyslania jsona
pub struct Wydarzenie {
    pub nazwa: String,
    pub data: String,
}




pub fn pobierz_kalendarze() -> Result<Vec<Wydarzenie>, String> 
{

    let url = "link_ics_google";


    let text = match pobieranie_z_api::pobierz_tekst(url)
    {
        Ok(t) => t,
        Err(err) => return Err(err),
    };


    let mut wydarzenia = Vec::new();



    for badana_wartosc in text.split("BEGIN:VEVENT").skip(1)
    {
        let mut nazwa = String::new();
        
        let mut data = String::new();

        for linia in badana_wartosc.lines()
        {
            if linia == "END:VEVENT"
            {
                break;
            }

            let Some((klucz, wartosc)) = linia.split_once(':') else 
            {
                continue;
            };
        
            if klucz == "SUMMARY" || klucz.starts_with("SUMMARY;") 
            {
                nazwa = wartosc.to_string();
            } 
            else if klucz == "DTSTART" || klucz.starts_with("DTSTART;") 
            {
                data = wartosc.to_string();
            }
        }

        if !nazwa.is_empty() && !data.is_empty() {
            wydarzenia.push(Wydarzenie { nazwa, data });
        }
    }

    Ok(wydarzenia)
}