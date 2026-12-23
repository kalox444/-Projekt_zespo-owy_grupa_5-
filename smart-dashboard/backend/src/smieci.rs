use serde::Serialize;
use serde::Deserialize;



#[derive(Serialize)]
pub struct SmieciDoMain
{
    pub data:String,
    pub rodzaj:String,
}

pub fn pobierz_smieci() -> Result<Vec<SmieciDoMain>, String>
{

    std::fs::read_to_string("../Data/smieci.json")
}