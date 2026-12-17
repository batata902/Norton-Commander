use std::collections::HashMap;

pub struct Headers {
    headers: HashMap<String, String>
}

impl Headers {
    pub fn new() -> Self {
        Self { headers: HashMap::new() }
    }

    pub fn from(&mut self, headers: Vec<(&str, &str)>) -> &mut Self {
        for (k, v) in headers {
            let key: String = String::from(k);
            let value: String = String::from(v);

            self.headers.insert(key, value);
        }

        self
    }
}

impl std::fmt::Display for Headers {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let mut headers: String = String::new();

        for (k, v) in self.headers.iter() {
            let part: String = format!("{}: {}\r\n", k, v);
            headers.push_str(&part);
        }
        headers.push_str("\r\n");

        write!(f, "{}", headers)
    }
}


pub fn parse_raw_headers(headers: &[String]) -> Headers {
    let mut h: Headers = Headers::new();

    let parsed_h: Vec<(&str, &str)> = headers.iter().filter_map(|element| {
        element.split_once(":").map(|(k ,v)| (k.trim(), v.trim()))
    }).collect();

    h.from(parsed_h);

    h
}