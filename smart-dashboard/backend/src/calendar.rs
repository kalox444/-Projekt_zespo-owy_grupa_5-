use crate::pobieranie_z_api;
use serde::Serialize;

#[derive(Serialize)]
pub struct Wydarzenie
{
    pub data: String,
    pub nazwa: String,
}

pub fn pobierz_kalendarze() -> Result<Vec<Wydarzenie>, String>
{
    let teraz_data = chrono::Local::now().date_naive();
    let dzisiaj = teraz_data.format("%Y%m%d").to_string();
    let jutro = (teraz_data + chrono::Duration::days(1)).format("%Y%m%d").to_string();

    let url = "https://calendar.google.com/calendar/ical/celcomalto%40gmail.com/private-521d2e2f9729f50009e487ad75b3179f/basic.ics";

    let text = match pobieranie_z_api::pobierz_tekst(url)
    {
        Ok(t) => t,
        Err(err) => return Err(err),
    };

    let mut wyniki = Vec::new();
    let mut na_jutro = Vec::new();
    let mut nazwa = String::new();
    let mut data = String::new();

    for linia in text.lines()
    {
        if linia.starts_with("SUMMARY:")
        {
            nazwa = linia.replace("SUMMARY:", "");
        }
        else if linia.starts_with("DTSTART")
        {
            data = linia.to_string();
        }
        else if linia == "END:VEVENT"
        {
            if !nazwa.is_empty()
            {
                if data.contains(&dzisiaj)
                {
                    wyniki.push(Wydarzenie { data: "dzisiaj".to_string(), nazwa: nazwa.clone() });
                }
                else if data.contains(&jutro)
                {
                    na_jutro.push(Wydarzenie { data: "jutro".to_string(), nazwa: nazwa.clone() });
                }
            }

            nazwa.clear();
            data.clear();
        }
    }

    wyniki.extend(na_jutro);

    Ok(wyniki)
}