use crate::logos::{NAMES, SEROST};

fn normalize(name: &str) -> String {
    name.chars()
        .filter(char::is_ascii_alphanumeric)
        .map(|c| c.to_ascii_lowercase())
        .collect::<String>()
        .replace("linux", "")
}

fn exact(key: &str) -> Option<usize> {
    let key = match key {
        "rhel" | "redhatenterprise" => "redhat",
        "pop" => "popos",
        "neon" => "kdeneon",
        "opensusetumbleweed" => "tumbleweed",
        "opensuseleap" => "opensuse",
        "zorinos" => "zorin",
        "elementaryos" => "elementary",
        "guixsystem" => "guix",
        "adlie" => "adelie",
        "crystalos" => "crystal",
        "dahlia" => "dahliaos",
        "peppermintos" => "peppermint",
        "thl" | "tfhl" => "tinfoilhat",
        "smgl" | "sourcemagegnu" => "sourcemage",
        "fromscratch" | "blfs" => "lfs",
        "condresos" => "condres",
        "cld" | "cldx" | "cldg" | "cls" => "calculate",
        _ => key,
    };
    NAMES[..SEROST]
        .iter()
        .position(|name| normalize(name) == key)
        .filter(|&i| i >= 3)
}

// Prefer the longest continuous match, then the most letters in order.
// Both rows are indexed by the short, built-in logo name.
fn score(input: &str, logo: &str) -> (usize, usize) {
    let mut runs = vec![0; logo.len() + 1];
    let mut ordered = vec![0; logo.len() + 1];
    let mut longest = 0;
    for a in input.bytes() {
        let mut diagonal = 0;
        for (i, b) in logo.bytes().enumerate() {
            let prev = ordered[i + 1];
            ordered[i + 1] = if a == b {
                diagonal + 1
            } else {
                prev.max(ordered[i])
            };
            diagonal = prev;
        }
        for (i, b) in logo.bytes().enumerate().rev() {
            runs[i + 1] = if a == b { runs[i] + 1 } else { 0 };
            longest = longest.max(runs[i + 1]);
        }
    }
    (longest, ordered[logo.len()])
}

fn choose(names: &[&str], like: &str) -> usize {
    let keys: Vec<_> = names
        .iter()
        .map(|name| normalize(name))
        .filter(|k| !k.is_empty())
        .collect();
    if let Some(i) = keys.iter().find_map(|k| exact(k)) {
        return i;
    }
    let family = like
        .split_whitespace()
        .find_map(|name| exact(&normalize(name)));
    let mut best = (0, 0, false, 0);
    let mut selected = 0;
    for (i, name) in NAMES[..SEROST].iter().enumerate().skip(3) {
        if name.starts_with("windows") {
            continue;
        }
        let logo = normalize(name);
        for key in &keys {
            let (run, letters) = score(key, &logo);
            let rank = (run, letters, Some(i) == family, usize::MAX - logo.len());
            if run > 0 && rank > best {
                best = rank;
                selected = i;
            }
        }
    }
    if best.0 < 3 {
        family.unwrap_or(selected)
    } else {
        selected
    }
}

#[cfg(any(target_os = "linux", test))]
pub fn linux(release: &str) -> usize {
    let value = |key: &str| {
        release
            .lines()
            .filter_map(|line| line.split_once('='))
            .find(|(k, _)| k.trim() == key)
            .map(|(_, v)| v.trim().trim_matches(['"', '\'']))
            .unwrap_or("")
    };
    let id = value("ID");
    let name = value("NAME");
    let pretty = value("PRETTY_NAME");
    choose(&[id, name, pretty], value("ID_LIKE"))
}

#[cfg(any(not(target_os = "linux"), test))]
pub fn system(name: &str) -> usize {
    let key = normalize(name);
    if key.contains("windows") {
        for version in [
            "windows11",
            "windows10",
            "windows81",
            "windows8",
            "windows7",
        ] {
            if key.contains(version) {
                return exact(version).unwrap();
            }
        }
        return exact("windows11").unwrap();
    }
    choose(&[name], "")
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn known_systems() {
        for name in &NAMES[3..SEROST] {
            assert_eq!(NAMES[system(name)], *name)
        }
        for (release, expected) in [
            ("ID=nixos\nNAME=NixOS", "nixos"),
            ("ID='cachyos'\nID_LIKE=arch", "cachyos"),
            ("NAME=\"Gentoo Linux\"", "gentoo"),
            ("ID=pop\nNAME=Pop!_OS", "popos"),
            ("ID=opensuse-tumbleweed", "tumbleweed"),
            ("ID=rhel", "redhat"),
            ("PRETTY_NAME=\"Linux Mint 22\"", "linuxmint"),
            ("ID=ubuntu\nNAME=Ubuntu", "ubuntu"),
        ] {
            assert_eq!(NAMES[linux(release)], expected, "{release}")
        }
        assert_eq!(NAMES[system("Microsoft Windows 8.1 Pro")], "windows8.1");
        assert_eq!(NAMES[system("FreeBSD 14.2")], "freebsd");
    }
    #[test]
    fn similar_names() {
        assert_ne!(linux("ID=serost"), SEROST);
        for (release, expected) in [
            ("ID=archcraft-lite\nID_LIKE=arch", "archcraft"),
            ("NAME=Super Gentoo Remix\nID_LIKE=debian", "gentoo"),
            ("ID=kubuntux", "kubuntu"),
            ("ID=cachy-custom", "cachyos"),
            ("ID=xyz\nID_LIKE=\"ubuntu debian\"", "ubuntu"),
            ("", "snow"),
        ] {
            assert_eq!(NAMES[linux(release)], expected, "{release}")
        }
    }
}
