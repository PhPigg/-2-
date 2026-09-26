use time::format_description::well_known::Rfc3339;
use time::OffsetDateTime;

pub fn fmt(dt: OffsetDateTime) -> String {
    dt.format(&Rfc3339).expect("format date")
}

pub fn fmt_opt(dt: Option<OffsetDateTime>) -> Option<String> {
    dt.map(fmt)
}

pub fn parse(s: &str) -> Result<OffsetDateTime, Box<dyn std::error::Error>> {
    Ok(OffsetDateTime::parse(s, &Rfc3339)?)
}

pub fn parse_opt(s: Option<String>) -> Result<Option<OffsetDateTime>, Box<dyn std::error::Error>> {
    match s {
        Some(v) => Ok(Some(parse(&v)?)),
        None => Ok(None),
    }
}
