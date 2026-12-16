use crate::modules::traits::{Module, ModuleRegistry};
use crate::register;

use reqwest::{
    Client,
    header::HeaderMap,
};
use serde::Deserialize;

const NVD_API: &str = "https://services.nvd.nist.gov/rest/json/cves/2.0";

pub struct Mapx {
    url: Option<String>,
    search: Option<String>,
    client: Client,
}

#[derive(Debug, Deserialize)]
struct NvdResponse {
    vulnerabilities: Vec<VulnerabilityEntry>,
}

#[derive(Debug, Deserialize)]
struct VulnerabilityEntry {
    cve: Cve,
}

#[derive(Debug, Deserialize)]
struct Cve {
    id: String,
    descriptions: Vec<Description>,
}

#[derive(Debug, Deserialize)]
struct Description {
    lang: String,
    value: String,
}

impl Mapx {
    pub fn new() -> Box<dyn Module> {
        Box::new(Self {
            url: None,
            search: None,
            client: Client::builder()
                .user_agent("Mapx/1.0")
                .build()
                .expect("Failed to create HTTP client"),
        })
    }

    fn extract_technologies(headers: &HeaderMap) -> Vec<String> {
        let interesting_headers = [
            "server",
            "x-powered-by",
            "x-generator",
            "via",
            "platform",
            "panel",
        ];

        let mut technologies = Vec::new();

        println!("\n[Infrastructure Metadata]");

        for name in interesting_headers {
            if let Some(value) = headers.get(name) {
                if let Ok(value) = value.to_str() {
                    println!("{:<20} {}", name, value);
                    technologies.push(value.to_string());
                }
            }
        }

        technologies.sort();
        technologies.dedup();

        technologies
    }

    async fn search_cves(
        &self,
        technology: &str,
    ) -> Result<(), String> {
        println!("\n[Searching NVD] {}", technology);

        let response = self.client
            .get(NVD_API)
            .query(&[
                ("keywordSearch", technology),
                ("resultsPerPage", "10"),
            ])
            .send()
            .await
            .map_err(|e| format!("NVD request failed: {}", e))?;

        if !response.status().is_success() {
            return Err(format!(
                "NVD returned HTTP {}",
                response.status()
            ));
        }

        let data: NvdResponse = response
            .json()
            .await
            .map_err(|e| format!("NVD parsing failed: {}", e))?;

        if data.vulnerabilities.is_empty() {
            println!("No matching CVEs found.");
            return Ok(());
        }

        println!(
            "\nFound {} CVEs:",
            data.vulnerabilities.len()
        );

        for entry in data.vulnerabilities {
            let cve = entry.cve;

            println!("\n----------------------------------");
            println!("CVE: {}", cve.id);

            if let Some(description) = cve.descriptions
                .iter()
                .find(|d| d.lang == "en")
            {
                println!("Description: {}", description.value);
            }

            println!(
                "Reference: https://nvd.nist.gov/vuln/detail/{}",
                cve.id
            );
        }

        Ok(())
    }
}

#[async_trait::async_trait]
impl Module for Mapx {
    async fn init(&mut self, args: &[String]) {
        self.url = None;
        self.search = None;

        let mut i = 1;

        while i < args.len() {
            match args[i].as_str() {
                "--search" | "-s" => {
                    if i + 1 < args.len() {
                        self.search = Some(args[i + 1..].join(" "));
                        break;
                    }
                }

                value if !value.starts_with('-') => {
                    self.url = Some(value.to_string());
                }

                _ => {}
            }

            i += 1;
        }
    }

    async fn run(&mut self) -> Result<(), String> {
        println!("==================================");
        println!("          MAPX CVE  INCEPTOR      ");
        println!("==================================");

    
        if let Some(technology) = &self.search {
            if technology.trim().is_empty() {
                return Err("Usage: mapx --search <technology>".into());
            }

            println!("\n[Direct Technology Search]");
            println!("Technology: {}", technology);

            return self.search_cves(technology).await;
        }


        let url = self.url
            .as_ref()
            .ok_or("Usage: mapx <url> | mapx --search <technology>")?;

        println!("\n[Target]");
        println!("{}", url);

        let response = self.client
            .get(url)
            .send()
            .await
            .map_err(|e| format!("HTTP request failed: {}", e))?;

        println!("\n[HTTP Information]");
        println!("Status: {}", response.status());
        println!("Version: {:?}", response.version());

        let technologies =
            Self::extract_technologies(response.headers());

        if technologies.is_empty() {
            println!("\nNo technology metadata exposed.");
            return Ok(());
        }

        println!("\n[Technology Discovery]");
        println!("Found {} metadata entries.", technologies.len());

        for technology in technologies.iter().take(5) {
            if let Err(error) = self.search_cves(technology).await {
                eprintln!("[Warning] {}", error);
            }
        }

        println!("\n==================================");
        println!("         INSPECTION DONE          ");
        println!("==================================");

        Ok(())
    }
}

register!(Mapx, "mapx");

