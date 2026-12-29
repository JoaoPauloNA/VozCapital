use chrono::{Local, NaiveDate, NaiveDateTime, TimeZone, Utc};
use serde::{Deserialize, Serialize};
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Appointment {
    pub title: String,
    pub utc: i64,
    #[serde(default)]
    pub remind: bool,
}
impl Appointment {
    pub fn display(&self) -> String {
        Local
            .timestamp_opt(self.utc, 0)
            .single()
            .map(|d| format!("{}   ·   {}", d.format("%d/%m/%Y %H:%M"), self.title))
            .unwrap_or_else(|| self.title.clone())
    }
}
fn timestamp(head: &str, val: &str) -> Result<i64, String> {
    let t = val.trim_end_matches('Z');
    let dt = if t.len() == 8 {
        NaiveDate::parse_from_str(t, "%Y%m%d")
            .ok()
            .and_then(|v| v.and_hms_opt(0, 0, 0))
    } else {
        NaiveDateTime::parse_from_str(t, "%Y%m%dT%H%M%S").ok()
    }
    .ok_or("Data inválida")?;
    if val.ends_with('Z') {
        return Ok(Utc.from_utc_datetime(&dt).timestamp());
    }
    let zone = head.split(';').find_map(|p| {
        p.split_once('=')
            .filter(|(k, _)| k.eq_ignore_ascii_case("TZID"))
            .map(|(_, z)| z.trim_matches('"'))
    });
    if let Some(z) = zone {
        let tz: chrono_tz::Tz = z.parse().map_err(|_| format!("Fuso desconhecido: {z}"))?;
        tz.from_local_datetime(&dt)
            .single()
            .map(|x| x.timestamp())
            .ok_or_else(|| "Horário ambíguo ou inexistente.".into())
    } else {
        Local
            .from_local_datetime(&dt)
            .single()
            .map(|x| x.timestamp())
            .ok_or_else(|| "Horário local ambíguo.".into())
    }
}
pub fn agenda(input: &str) -> Result<Vec<Appointment>, String> {
    if input.len() > 2_000_000 {
        return Err("O calendário excede 2 MB.".into());
    }
    let unfolded = input
        .replace("\r\n", "\n")
        .replace("\r", "\n")
        .replace("\n ", "")
        .replace("\n\t", "");
    let mut rows = Vec::new();
    let mut active = false;
    let mut skip = false;
    let mut depth = 0;
    let mut title = String::new();
    let mut time = None;
    for line in unfolded.lines() {
        let Some((head, val)) = line.split_once(':') else {
            continue;
        };
        let key = head
            .split(';')
            .next()
            .unwrap_or_default()
            .to_ascii_uppercase();
        match (key.as_str(), val) {
            ("BEGIN", "VEVENT") => {
                active = true;
                skip = false;
                depth = 0;
                title.clear();
                time = None;
            }
            ("END", "VEVENT") if active => {
                active = false;
                if !skip {
                    if let Some(utc) = time {
                        rows.push(Appointment {
                            utc,
                            title: if title.trim().is_empty() {
                                "Sem título".to_string()
                            } else {
                                title.clone()
                            },
                            remind: false,
                        });
                    }
                }
            }
            ("BEGIN", _) if active => depth += 1,
            ("END", _) if active && depth > 0 => depth -= 1,
            _ if !active || depth > 0 => (),
            ("SUMMARY", _) => {
                title = val
                    .replace("\\,", ",")
                    .replace("\\;", ";")
                    .replace("\\n", " ")
                    .replace("\\\\", "\\")
            }
            ("STATUS", "CANCELLED") => skip = true,
            ("DTSTART", _) => time = Some(timestamp(head, val)?),
            _ => (),
        }
    }
    rows.sort_by_key(|e| e.utc);
    rows.dedup_by(|a, b| a.title == b.title && a.utc == b.utc);
    if rows.is_empty() {
        return Err("Nenhum compromisso válido.".into());
    }
    Ok(rows)
}
