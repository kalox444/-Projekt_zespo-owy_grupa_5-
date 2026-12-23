use serde::Serialize;
use serde::Deserialize;



#[derive(Serialize, Deserialize)]
pub struct SmieciDoMain
{
    pub data:String,
    pub rodzaj:String,
}

pub fn pobierz_smieci() -> Result<Vec<SmieciDoMain>, String>
{

    let plik = match std::fs::read_to_string("../Data/smieci.json")
    {
        Ok(plik)=> plik,
        Err(blad) =>
        {
            return Err(format!("blad podczas otiwerania smieci.json -- {}", blad))
        }
    };


    let pobrany_json:Vec<SmieciDoMain> = match serde_json::from_str(&plik)
    {
        Ok(json) => json,
        Err(blad) =>
        {
            return Err(format!("Blad podczas parswoania string do json -- {}", blad))

        }
    };

    let data_pobranie = chrono::Local::now().date_naive();



    let mut smieci_do_wyslania: Vec<SmieciDoMain> = Vec::new();


    for wpis in pobrany_json
    {
        let data_wywozu = match chrono::NaiveDate::parse_from_str(&wpis.data,"%Y-%m-%d")
        {
            Ok(d) => d,
            Err(blad) =>
            {
                eprintln!("Blad podczas parsowania daty ze string ja naiveDate -- {}", blad);
                continue
            }
        };

        let dni = (data_wywozu - data_pobranie).num_days();


        if dni >= 0 && dni <= 7
        {
            smieci_do_wyslania.push(wpis);
        }

    }

    Ok(smieci_do_wyslania)

}