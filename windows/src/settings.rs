use std::fs::{self, File};
use std::io::{self, Read, Write};
use std::net::Ipv4Addr;
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use url::{Host, Url};

const MAX_CUSTOM: usize = 64;
const MAX_BYTES: u64 = 128 * 1024;
const EDIT_ERROR: &str = "Choose a saved Worldwide server to change.";

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct Server {
    pub name: String,
    pub origin: String,
}

impl Server {
    pub fn allows(&self, uri: &str) -> bool {
        origin(uri, false).as_deref() == Some(self.origin.as_str())
    }

    // Preserve the WebView2 directory used by the original Windows viewer.
    pub fn profile_id(&self) -> String {
        format!("{:X}", Sha256::digest(self.origin.as_bytes()))[..24].to_owned()
    }
}

fn local_ipv4(addr: Ipv4Addr) -> bool {
    addr.is_loopback()
        || addr.is_private()
        || addr.is_link_local()
        || matches!(addr.octets(), [100, 64..=127, _, _])
}

fn local_host(host: Host<&str>) -> bool {
    match host {
        Host::Domain(name) => {
            !name.contains('.')
                || [".localhost", ".local", ".lan", ".home.arpa"]
                    .iter()
                    .any(|suffix| name.ends_with(*suffix))
        }
        Host::Ipv4(addr) => local_ipv4(addr),
        Host::Ipv6(addr) => {
            addr.is_loopback()
                || addr.is_unique_local()
                || addr.is_unicast_link_local()
                || addr.to_ipv4_mapped().is_some_and(local_ipv4)
        }
    }
}

// Validate raw authority and pasted paths before URL normalization can discard
// empty credentials, extra slashes or dot segments. Never save paths or queries.
fn origin(input: &str, root_only: bool) -> Option<String> {
    let limit = if root_only { 512 } else { 16_384 };
    if input.encode_utf16().count() > limit
        || input.contains('\\')
        || input.chars().any(char::is_control)
    {
        return None;
    }
    let (scheme, rest) = input.split_once("://")?;
    if !scheme.eq_ignore_ascii_case("https") && !scheme.eq_ignore_ascii_case("http") {
        return None;
    }
    let (authority, path) = rest.split_at(rest.find(['/', '?', '#']).unwrap_or(rest.len()));
    if authority.is_empty()
        || authority.ends_with(':')
        || authority.contains(['@', '%'])
        || authority.chars().any(char::is_whitespace)
    {
        return None;
    }
    if root_only
        && !matches!(
            path,
            "" | "/" | "/netgraph" | "/netgraph/" | "/terminal" | "/terminal/"
        )
    {
        return None;
    }

    let url = Url::parse(input).ok()?;
    let host = url.host()?;
    if let Host::Domain(name) = &host {
        if name.len() > 253
            || name.split('.').any(|label| {
                label.is_empty()
                    || label.len() > 63
                    || !label
                        .bytes()
                        .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_'))
            })
        {
            return None;
        }
    }
    if url.port() == Some(0) || (url.scheme() == "http" && !local_host(host)) {
        return None;
    }
    Some(url.origin().ascii_serialization())
}

#[derive(Clone, Debug)]
pub struct Settings {
    pub servers: Vec<Server>,
    pub current: usize,
    pub width: f64,
    pub height: f64,
    pub maximized: bool,
    pub always_on_top: bool,
    examples_added: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            servers: vec![Server {
                name: "CartoLite Canada".into(),
                origin: "https://carto.canadaverse.org".into(),
            }],
            current: 0,
            width: 1280.0,
            height: 800.0,
            maximized: false,
            always_on_top: false,
            examples_added: false,
        }
    }
}

impl Settings {
    pub fn add_examples(&mut self) {
        if self.examples_added {
            return;
        }
        // Offer each example once, including on upgrade. Existing names, aliases
        // and a full server list take precedence over the suggested entries.
        for (name, address) in [
            ("EastMesh", "https://carto.eastmesh.au"),
            ("Flatus Lifir", "https://move.flatuslifir.is"),
        ] {
            let _ = self.save_server(name, address, None);
        }
        self.examples_added = true;
    }

    pub fn save_server(
        &mut self,
        name: &str,
        address: &str,
        editing: Option<usize>,
    ) -> Result<usize, String> {
        let index = match editing {
            Some(i) if i == 0 || i >= self.servers.len() => return Err(EDIT_ERROR.into()),
            Some(i) => i,
            None if self.servers.len() > MAX_CUSTOM => {
                return Err("Remove a saved server before adding another.".into());
            }
            None => self.servers.len(),
        };
        let name = name.trim();
        if name.is_empty() || name.encode_utf16().count() > 48 || name.chars().any(char::is_control)
        {
            return Err("Enter a server name of 1 to 48 characters.".into());
        }
        let origin = origin(address.trim(), true).ok_or(
            "Enter an HTTPS address without a path or credentials. Local servers can use HTTP.",
        )?;
        let folded = name.to_lowercase();
        for (i, server) in self.servers.iter().enumerate() {
            if i == index {
                continue;
            }
            if server.origin == origin {
                return Err("This server address is already saved.".into());
            }
            if server.name.to_lowercase() == folded {
                return Err("Choose a different name for this server.".into());
            }
        }
        let server = Server {
            name: name.into(),
            origin,
        };
        if editing.is_some() {
            self.servers[index] = server;
        } else {
            self.servers.push(server);
        }
        Ok(index)
    }

    pub fn remove(&mut self, index: usize) -> Result<(), String> {
        if index == 0 || index >= self.servers.len() {
            return Err(EDIT_ERROR.into());
        }
        self.servers.remove(index);
        if self.current == index {
            self.current = 0;
        } else if self.current > index {
            self.current -= 1;
        }
        Ok(())
    }

    pub fn load(file: &Path) -> Self {
        let mut settings = Self::default();
        let mut bytes = Vec::new();
        let read = File::open(file).and_then(|f| f.take(MAX_BYTES + 1).read_to_end(&mut bytes));
        if read.is_err() || bytes.len() as u64 > MAX_BYTES {
            return settings;
        }
        let Ok(data) = serde_json::from_slice::<Value>(&bytes) else {
            return settings;
        };
        // Revalidate each saved entry independently. A damaged profile should
        // neither shadow Canada nor invalidate other users' saved servers.
        if let Some(entries) = data["Servers"].as_array() {
            for entry in entries.iter().take(MAX_CUSTOM) {
                if let Ok(server) = Server::deserialize(entry) {
                    let _ = settings.save_server(&server.name, &server.origin, None);
                }
            }
        }
        if let Some(current) = data["Current"].as_str() {
            settings.current = settings
                .servers
                .iter()
                .position(|s| s.origin == current)
                .unwrap_or(0);
        }
        if let Some(width) = data["Width"]
            .as_f64()
            .filter(|v| (480.0..=16384.0).contains(v))
        {
            settings.width = width;
        }
        if let Some(height) = data["Height"]
            .as_f64()
            .filter(|v| (320.0..=16384.0).contains(v))
        {
            settings.height = height;
        }
        settings.maximized = data["Maximized"].as_bool().unwrap_or(false);
        settings.always_on_top = data["AlwaysOnTop"].as_bool().unwrap_or(false);
        settings.examples_added = data["ExamplesAdded"].as_bool().unwrap_or(false);
        settings
    }

    pub fn save(&self, file: &Path) -> io::Result<()> {
        let current = self
            .servers
            .get(self.current)
            .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "Choose a saved server."))?;
        // Keep the Windows 1.0 JSON schema so upgrades and rollbacks both work.
        let data = json!({
            "Servers": &self.servers[1..],
            "Current": current.origin,
            "Width": self.width,
            "Height": self.height,
            "Maximized": self.maximized,
            "AlwaysOnTop": self.always_on_top,
            "ExamplesAdded": self.examples_added,
        });
        if let Some(folder) = file.parent() {
            fs::create_dir_all(folder)?;
        }
        let stamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos();
        let tmp = file.with_extension(format!("{}.{stamp}.tmp", std::process::id()));
        let mut stream = File::create_new(&tmp)?;
        let written = stream
            .write_all(data.to_string().as_bytes())
            .and_then(|_| stream.sync_all());
        drop(stream);
        let result = written.and_then(|_| fs::rename(&tmp, file));
        if result.is_err() {
            let _ = fs::remove_file(tmp);
        }
        result
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn test_folder(case: &str) -> std::path::PathBuf {
        let stamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let folder =
            std::env::temp_dir().join(format!("cartolite-{case}-{}-{stamp}", std::process::id()));
        fs::create_dir(&folder).unwrap();
        folder
    }

    #[test]
    fn example_upgrade_preserves_aliases_and_selection() {
        let folder = test_folder("upgrade");
        let path = folder.join("settings.json");
        fs::write(
            &path,
            r#"{"Servers":[{"Name":"Home", "Origin":"https://carto.eastmesh.au"}],
            "Current":"https://carto.eastmesh.au"}"#,
        )
        .unwrap();
        let mut settings = Settings::load(&path);
        settings.add_examples();
        assert_eq!(settings.current, 1);
        assert_eq!(settings.servers[1].name, "Home");
        assert_eq!(settings.servers[2].name, "Flatus Lifir");
        assert_eq!(settings.servers.len(), 3);
        fs::remove_file(path).unwrap();
        fs::remove_dir(folder).unwrap();

        let mut conflict = Settings::default();
        conflict
            .save_server("eastmesh", "https://other.example", None)
            .unwrap();
        conflict.add_examples();
        assert_eq!(conflict.servers[1].origin, "https://other.example");
        assert_eq!(conflict.servers.len(), 3);
    }

    #[test]
    fn removed_and_edited_examples_do_not_return_on_restart() {
        let folder = test_folder("examples");
        let path = folder.join("settings.json");
        let mut settings = Settings::default();
        settings.add_examples();
        assert_eq!(settings.current, 0);
        assert_eq!(settings.servers[1].name, "EastMesh");
        assert_eq!(settings.servers[2].origin, "https://move.flatuslifir.is");
        settings
            .save_server("Home", "https://home.example", Some(1))
            .unwrap();
        settings.remove(2).unwrap();
        settings.save(&path).unwrap();
        let mut restored = Settings::load(&path);
        restored.add_examples();
        assert_eq!(restored.servers, settings.servers);
        assert_eq!(restored.servers.len(), 2);
        fs::remove_file(path).unwrap();
        fs::remove_dir(folder).unwrap();
    }

    #[test]
    fn canada_cannot_be_shadowed_or_changed() {
        let mut settings = Settings::default();
        assert!(settings.remove(0).is_err());
        assert!(settings
            .save_server("Edited", "https://other.example", Some(0))
            .is_err());
        assert!(settings
            .save_server("Alias", "https://CARTO.CANADAVERSE.ORG:443/", None)
            .is_err());
        assert!(settings
            .save_server("cartolite canada", "https://other.example", None)
            .is_err());
        assert_eq!(settings.servers, Settings::default().servers);
        assert_eq!(settings.current, 0);
    }

    #[test]
    fn edits_and_removals_preserve_the_selected_server() {
        let mut s = Settings::default();
        let a = s
            .save_server(" First ", " https://FIRST.example:443/ ", None)
            .unwrap();
        assert_eq!(s.servers[a].name, "First");
        assert_eq!(s.current, 0);
        s.current = a;
        assert!(s
            .save_server("Second", "https://first.example", None)
            .is_err());
        assert!(s
            .save_server("first", "https://second.example", None)
            .is_err());
        let b = s
            .save_server("Second", "https://second.example", None)
            .unwrap();
        assert!(s
            .save_server("First", "https://second.example", Some(a))
            .is_err());
        assert_eq!(s.servers[a].origin, "https://first.example");
        let edited = s
            .save_server("Updated", "http://mesh.local:8080", Some(a))
            .unwrap();
        assert_eq!(s.current, edited);
        assert_eq!(s.servers[edited].name, "Updated");
        s.remove(b).unwrap();
        assert_eq!(s.current, edited);
        assert!(s.remove(b).is_err());
        assert!(s
            .save_server("Stale", "https://other.example", Some(b))
            .is_err());
        s.current = s
            .save_server("Second", "https://second.example", None)
            .unwrap();
        s.remove(a).unwrap();
        assert_eq!(s.servers[s.current].name, "Second");
        s.remove(s.current).unwrap();
        assert_eq!(s.current, 0);
    }

    #[test]
    fn accepts_https_and_local_http_origins() {
        for (input, expected) in [
            ("https://MESH.example:443/netgraph/", "https://mesh.example"),
            (
                "https://mesh.example:8443/terminal",
                "https://mesh.example:8443",
            ),
            ("http://localhost:80/", "http://localhost"),
            ("http://127.0.0.1:8080", "http://127.0.0.1:8080"),
            ("http://[::1]:8080/", "http://[::1]:8080"),
            ("http://[fd00::1]/", "http://[fd00::1]"),
            ("http://[fe80::1]/", "http://[fe80::1]"),
            ("http://tower:8080", "http://tower:8080"),
            ("http://mesh.local:8080/terminal/", "http://mesh.local:8080"),
            ("http://mesh.lan", "http://mesh.lan"),
            ("http://mesh.home.arpa", "http://mesh.home.arpa"),
            ("http://10.0.0.1", "http://10.0.0.1"),
            ("http://192.168.1.5", "http://192.168.1.5"),
            ("http://172.31.1.5", "http://172.31.1.5"),
            ("http://169.254.0.8", "http://169.254.0.8"),
            ("http://100.64.0.8", "http://100.64.0.8"),
            ("http://100.127.1.8", "http://100.127.1.8"),
        ] {
            let mut settings = Settings::default();
            let index = settings.save_server("Mesh", input, None).unwrap();
            let server = &settings.servers[index];
            assert_eq!(server.origin, expected);
            assert!(server.allows(&format!("{expected}/netgraph/?node=synthetic#view")));
            assert!(server.allows(&format!("{expected}/terminal/")));
        }
    }

    #[test]
    fn rejects_unsafe_or_ambiguous_addresses() {
        let mut settings = Settings::default();
        for address in [
            "",
            "mesh.example",
            "https://",
            "https:////mesh.example",
            "https://@mesh.example/",
            "https://user:example@mesh.example/",
            "https://mesh.example/other",
            "https://mesh.example/private/../",
            "https://mesh.example//",
            "https://mesh.example/terminal/?node=abc",
            "https://mesh.example/netgraph/#fragment",
            "https://mesh.example:65536/",
            "https://mesh.example:0/",
            "https://mesh.example:/",
            "https://mesh.example\n/",
            "https://mesh.example./",
            "https://m%65sh.example/",
            "http://mesh.example/",
            "http://100.128.0.1/",
            "http://100.63.0.1/",
            "http://172.32.0.1/",
            "http://mesh.local.example/",
            "http://[2001:db8::1]/",
            "http://[::ffff:192.0.2.1]/",
            "file:///C:/data",
            r"https://mesh.example\elsewhere",
        ] {
            assert!(
                settings.save_server("Example", address, None).is_err(),
                "{address}"
            );
        }
        assert_eq!(settings.servers.len(), 1);
    }

    #[test]
    fn navigation_is_limited_to_the_selected_origin() {
        let server = Server {
            name: "Mesh".into(),
            origin: "https://mesh.example".into(),
        };
        for uri in [
            "https://mesh.example:8443",
            "https://mesh.example.elsewhere.example",
            "http://mesh.example",
            "https://@mesh.example/",
            "https://user@mesh.example/",
            "https://mesh.example@elsewhere.example/",
            r"https://elsewhere.example\@mesh.example",
            "data:text/plain,example",
            "javascript:void(0)",
            "file:///C:/data",
            "about:blank",
            "//mesh.example/",
        ] {
            assert!(!server.allows(uri), "{uri}");
        }
        assert!(server.allows("https://MESH.example:443/?node=synthetic#link"));
        assert!(!server.allows(&format!("https://mesh.example/{}", "a".repeat(16_384))));
    }

    #[test]
    fn supports_existing_profile_directories() {
        let server = Server {
            name: "Synthetic".into(),
            origin: "abc".into(),
        };
        assert_eq!(server.profile_id(), "BA7816BF8F01CFEA414140DE");
    }

    #[test]
    fn windows_v1_settings_round_trip_and_damaged_files_recover() {
        let folder = test_folder("settings");
        let path = folder.join("viewer/settings.json");
        let mut settings = Settings::load(&path);
        settings.current = settings
            .save_server("Local", "http://localhost:8080", None)
            .unwrap();
        settings.save(&path).unwrap();
        settings.width = 1480.0;
        settings.height = 920.0;
        settings.always_on_top = true;
        settings.maximized = true;
        settings.save(&path).unwrap();
        let saved = Settings::load(&path);
        assert_eq!(saved.servers, settings.servers);
        assert_eq!(saved.current, settings.current);
        assert_eq!((saved.width, saved.height), (1480.0, 920.0));
        assert!(saved.always_on_top && saved.maximized);
        assert_eq!(fs::read_dir(path.parent().unwrap()).unwrap().count(), 1);
        let disk: Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
        assert_eq!(
            disk["Servers"],
            json!([{"Name":"Local", "Origin":"http://localhost:8080"}])
        );
        assert_eq!(disk["Current"], "http://localhost:8080");
        assert_eq!(disk["AlwaysOnTop"], true);

        fs::write(
            &path,
            r#"{"Width":-1, "Height":123456, "Current":"https://other.example",
            "Servers":[null, {}, {"Name":"Broken","Origin":"https://user:example@other.example"},
                {"Name":"Valid","Origin":"https://mesh.example"},
                {"Name":"Duplicate","Origin":"https://mesh.example"}]}"#,
        )
        .unwrap();
        let repaired = Settings::load(&path);
        assert_eq!(repaired.servers.len(), 2);
        assert_eq!(repaired.servers[1].name, "Valid");
        assert_eq!(repaired.current, 0);
        assert_eq!((repaired.width, repaired.height), (1280.0, 800.0));

        fs::write(&path, "{").unwrap();
        assert_eq!(Settings::load(&path).servers, Settings::default().servers);
        fs::write(
            &path,
            " ".repeat(MAX_BYTES as usize) + r#"{"Maximized":true}"#,
        )
        .unwrap();
        assert!(!Settings::load(&path).maximized);
        fs::remove_file(&path).unwrap();
        fs::remove_dir(path.parent().unwrap()).unwrap();
        fs::remove_dir(folder).unwrap();
    }

    #[test]
    fn limits_count_and_label_length_while_permitting_edits() {
        let mut s = Settings::default();
        for name in [" ", "Multi\nline", &"a".repeat(49), &"🌎".repeat(25)] {
            assert!(s.save_server(name, "https://mesh.example", None).is_err());
        }
        for n in 0..64 {
            s.save_server(
                &format!("Server {n}"),
                &format!("https://mesh{n}.example"),
                None,
            )
            .unwrap();
        }
        assert!(s
            .save_server("Overflow", "https://more.example", None)
            .is_err());
        assert_eq!(
            s.save_server("Other", "https://other.example", Some(1))
                .unwrap(),
            1
        );
    }
}
