use std::time::Duration;

pub fn pobierz_tekst(url: &str) -> Result<String, String>{
    


    let mut response = match ureq::get(url)
        .config()
        .timeout_global(Some(Duration::from_secs(10)))
        .build()
        .call() 
        
        {
        Ok(resp) => resp,
        Err(err) => {
            return Err(format!("blad podczas pobierania {url}: {err}")); // format! zwarca string, println nic ()
        }
    };

    //                      Returns a mutable reference to the associated HTTP body + na string 
    let text = match response.body_mut().read_to_string() {
        Ok(t) => t,
        Err(err) => {
            return Err(format!("blad podczas czytania tresci z {url}: {err}"));
        }
    };

    Ok(text)
}
