use crate::modules::httpfuzzer::config::Headers;

// In some location we will have the "FUZZ" keyword, 
// so we will just replace it on the fuzzer module main code
pub struct HTTPRequest <'a> {
    method: &'a str,
    uri: &'a str,
    version: &'a str, // 1.1 Default
    headers: Headers,
    body: &'a str
}

impl <'a> HTTPRequest <'a> {
    pub fn new(method: &'a str, uri: &'a str, headers: Headers, body: &'a str) -> Self {
        let version: &'a str = "1.1";
        Self {
            method,
            uri,
            version,
            headers,
            body
        }
    }

    fn create_request_line(&self) -> String {
        format!("{} {} HTTP/{}\r\n", self.method, self.uri, self.version)
    }

    fn create_headers_section(&self) -> String {
        self.headers.to_string()
    }

    fn create_body_section(&self) -> String {
        self.body.to_string()
    }

}


impl <'a> std::fmt::Display for HTTPRequest <'a> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let mut request = String::new();

        request.push_str(&self.create_request_line());
        request.push_str(&self.create_headers_section());
        request.push_str(&self.create_body_section());

        write!(f, "{}", request)
    }
}