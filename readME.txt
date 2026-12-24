# Dashboard domowy

Dashboard w Ruście (`tiny_http`) z frontendem w pliku `index.html`. Backend pobiera dane z API i lokalnych plików i oddaje je jako JSON, strona sama odświeża dane.

## Co jest na stronie
- **System:** CPU, RAM, uptime
- **Pogoda** i **czujnik InPost** (temp, ciśnienie, wilgotność, PM2.5, PM10)
- **Giełda**, **Kalendarz**, **Energa** (wyłączenia), **IMGW** (ostrzeżenia)
- **Śmieci:** najbliższe wywozy z `smieci.json` (7 dni; dziś na czerwono, reszta na zielono)
- **Mapa korków** (Leaflet + kafelki Google z ruchem)

## Uruchomienie
1. Wrzucic plik `Data/smieci.json` (format: lista obiektów `{"data": "YYYY-MM-DD", "rodzaj": "..."}`).
2. W folderze `backend/` odpalic:
   ```
   cargo run
   ```
3. Wejsc na przeglądarce na `http://127.0.0.1:9999`.

Wyłączenie serwera: `Ctrl+C` albo wejśc na `http://127.0.0.1:9999/stop`.

## Endpointy
`/`, `/system`, `/weather`, `/inpost`, `/stock`, `/calendar`, `/energa`, `/imgw`, `/smieci`, `/stop`

## Użyte rzeczy
Rust (`tiny_http`, `serde`, `serde_json`, `chrono` + reszta z `Cargo.toml`), HTML/CSS/JS, Leaflet.