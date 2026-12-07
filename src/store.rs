//! Arquivos: os contatos em ~/.local/share/mosaic/contacts.json (contrato
//! com Telefone e Mensagens), os recentes em people-recent.json. Gravação
//! atômica: arquivo temporário e rename. No modo demo nada é gravado.

use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

use crate::contact::{self, Contact, Email, Phone};
use crate::recent::{self, RecentEntry};

const CONTACTS_FILE: &str = "contacts.json";
const RECENT_FILE: &str = "people-recent.json";
const VCARD_FILE: &str = "contatos.vcf";

#[derive(Debug, Default)]
struct Paths {
    contacts: PathBuf,
    recent: PathBuf,
}

#[derive(Debug, Default)]
pub struct Store {
    pub contacts: Vec<Contact>,
    pub recent: Vec<RecentEntry>,
    /// O arquivo de contatos existe mas não pôde ser lido: nada é gravado
    /// por cima dele.
    pub broken: bool,
    /// `None` no modo demo.
    paths: Option<Paths>,
}

impl Store {
    pub fn open(demo: bool) -> Self {
        if demo {
            return Self::demo();
        }
        let dir = data_dir();
        let paths = Paths { contacts: dir.join(CONTACTS_FILE), recent: dir.join(RECENT_FILE) };
        let (mut contacts, broken) = load_contacts(&paths.contacts);
        contact::ensure_ids(&mut contacts, next_id);
        let mut recent = fs::read_to_string(&paths.recent).map(|t| recent::parse_recent(&t)).unwrap_or_default();
        recent::prune(&mut recent, &contacts);
        Self { contacts, recent, broken, paths: Some(paths) }
    }

    fn demo() -> Self {
        let contacts = demo_contacts();
        let mut recent = Vec::new();
        for (i, id) in ["demo-bruno", "demo-agata", "demo-helena"].into_iter().enumerate().rev() {
            recent::touch(&mut recent, id, now() - i as i64 * 3600);
        }
        Self { contacts, recent, broken: false, paths: None }
    }

    pub fn is_demo(&self) -> bool {
        self.paths.is_none()
    }

    pub fn save_contacts(&self) -> io::Result<()> {
        let Some(paths) = &self.paths else { return Ok(()) };
        if self.broken {
            return Err(io::Error::other("o arquivo de contatos não pôde ser lido"));
        }
        write_atomic(&paths.contacts, &contact::serialize_book(&self.contacts))
    }

    pub fn save_recent(&self) -> io::Result<()> {
        let Some(paths) = &self.paths else { return Ok(()) };
        write_atomic(&paths.recent, &recent::serialize_recent(&self.recent))
    }
}

/// Lê o arquivo de contatos. Sem arquivo: lista vazia. Arquivo que não se
/// consegue ler: lista vazia e `broken`, para não gravar por cima.
fn load_contacts(path: &Path) -> (Vec<Contact>, bool) {
    let text = match fs::read_to_string(path) {
        Ok(text) => text,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return (Vec::new(), false),
        Err(e) => {
            eprintln!("mosaic-people: {}: {e}", path.display());
            return (Vec::new(), true);
        }
    };
    match contact::parse_book(&text) {
        Ok(contacts) => (contacts, false),
        Err(e) => {
            eprintln!("mosaic-people: {}: {e}", path.display());
            (Vec::new(), true)
        }
    }
}

fn home() -> String {
    std::env::var("HOME").unwrap_or_default()
}

/// $XDG_DATA_HOME/mosaic ou ~/.local/share/mosaic.
pub fn data_dir() -> PathBuf {
    std::env::var("XDG_DATA_HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|_| PathBuf::from(home()).join(".local/share"))
        .join("mosaic")
}

/// Grava num temporário ao lado e renomeia: quem lê nunca vê meio arquivo.
pub fn write_atomic(path: &Path, text: &str) -> io::Result<()> {
    let dir = path.parent().ok_or_else(|| io::Error::other("caminho sem pasta"))?;
    fs::create_dir_all(dir)?;
    let name = path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
    let tmp = dir.join(format!(".{name}.{}.tmp", std::process::id()));
    let written = fs::File::create(&tmp).and_then(|mut file| {
        file.write_all(text.as_bytes())?;
        file.sync_all()
    });
    if let Err(e) = written.and_then(|()| fs::rename(&tmp, path)) {
        let _ = fs::remove_file(&tmp);
        return Err(e);
    }
    Ok(())
}

static ID_COUNTER: AtomicU64 = AtomicU64::new(0);

/// Um id novo, único neste processo.
pub fn next_id() -> String {
    let nanos = SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_nanos()).unwrap_or_default();
    contact::build_id(nanos, ID_COUNTER.fetch_add(1, Ordering::Relaxed))
}

pub fn now() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| i64::try_from(d.as_secs()).unwrap_or(i64::MAX))
        .unwrap_or_default()
}

/// "~/x" vira "<home>/x".
pub fn expand_home(path: &str, home: &str) -> PathBuf {
    let path = path.trim();
    if path == "~" {
        return PathBuf::from(home);
    }
    path.strip_prefix("~/").map_or_else(|| PathBuf::from(path), |rest| Path::new(home).join(rest))
}

/// Valor de uma chave de ~/.config/user-dirs.dirs
/// (`XDG_DOCUMENTS_DIR="$HOME/Documentos"`).
pub fn parse_user_dir(text: &str, key: &str, home: &str) -> Option<PathBuf> {
    let value = text
        .lines()
        .map(str::trim)
        .filter(|line| !line.starts_with('#'))
        .find_map(|line| line.strip_prefix(key)?.trim_start().strip_prefix('='))?
        .trim()
        .trim_matches('"');
    let path = value.replacen("$HOME", home, 1);
    (!path.is_empty()).then(|| PathBuf::from(path))
}

fn config_dir() -> PathBuf {
    std::env::var("XDG_CONFIG_HOME").map(PathBuf::from).unwrap_or_else(|_| PathBuf::from(home()).join(".config"))
}

fn documents_dir() -> PathBuf {
    let home = home();
    fs::read_to_string(config_dir().join("user-dirs.dirs"))
        .ok()
        .and_then(|text| parse_user_dir(&text, "XDG_DOCUMENTS_DIR", &home))
        .unwrap_or_else(|| PathBuf::from(&home).join("Documents"))
}

/// Onde importar e exportar por padrão: contatos.vcf na pasta Documentos.
pub fn default_vcard_path() -> PathBuf {
    documents_dir().join(VCARD_FILE)
}

/// Caminho digitado na tela ("~/…" aceito).
pub fn resolve_path(path: &str) -> PathBuf {
    expand_home(path, &home())
}

// ---------------------------------------------------------------------------
// Demo

struct DemoPerson {
    id: &'static str,
    first: &'static str,
    last: &'static str,
    company: &'static str,
    mobile: &'static str,
    email: &'static str,
    birthday: &'static str,
    favorite: bool,
}

const DEMO: [DemoPerson; 14] = [
    DemoPerson { id: "demo-agata", first: "Ágata", last: "Moreira", company: "Ateliê Moreira", mobile: "(67) 99988-1234", email: "agata@exemplo.com.br", birthday: "1990-03-15", favorite: true },
    DemoPerson { id: "demo-alvaro", first: "Álvaro", last: "Nunes", company: "", mobile: "(67) 99101-2020", email: "", birthday: "", favorite: false },
    DemoPerson { id: "demo-ana", first: "Ana Paula", last: "Ribeiro", company: "", mobile: "(67) 99230-4455", email: "anapaula@exemplo.com.br", birthday: "1987-11-02", favorite: false },
    DemoPerson { id: "demo-bruno", first: "Bruno", last: "Tavares", company: "Tavares Engenharia", mobile: "(11) 98765-0001", email: "bruno@exemplo.com", birthday: "", favorite: true },
    DemoPerson { id: "demo-camila", first: "Camila", last: "Duarte", company: "", mobile: "(21) 99654-3210", email: "", birthday: "1995-07-21", favorite: false },
    DemoPerson { id: "demo-debora", first: "Débora", last: "Lins", company: "", mobile: "(67) 99812-7788", email: "debora@exemplo.com.br", birthday: "", favorite: false },
    DemoPerson { id: "demo-eduardo", first: "Eduardo", last: "Prado", company: "Prado Advocacia", mobile: "(67) 99345-6789", email: "", birthday: "", favorite: false },
    DemoPerson { id: "demo-erica", first: "Érica", last: "Sato", company: "", mobile: "(41) 99777-1122", email: "erica@exemplo.com", birthday: "1992-01-30", favorite: false },
    DemoPerson { id: "demo-helena", first: "Helena", last: "Costa", company: "", mobile: "(67) 99456-0099", email: "helena@exemplo.com.br", birthday: "", favorite: true },
    DemoPerson { id: "demo-julia", first: "Júlia", last: "Mendes", company: "", mobile: "(67) 99678-3344", email: "", birthday: "2001-09-09", favorite: false },
    DemoPerson { id: "demo-otavio", first: "Otávio", last: "Reis", company: "", mobile: "(31) 99111-5566", email: "otavio@exemplo.com", birthday: "", favorite: false },
    DemoPerson { id: "demo-sofia", first: "Sofia", last: "Teixeira", company: "", mobile: "(67) 99222-8899", email: "", birthday: "", favorite: false },
    DemoPerson { id: "demo-vitoria", first: "Vitória", last: "Campos", company: "", mobile: "(67) 99333-1100", email: "vitoria@exemplo.com.br", birthday: "", favorite: false },
    DemoPerson { id: "demo-pizzaria", first: "", last: "", company: "Pizzaria Bella", mobile: "", email: "", birthday: "", favorite: false },
];

fn build_demo_contact(p: &DemoPerson) -> Contact {
    let phones = [("celular", p.mobile)].into_iter().filter(|(_, n)| !n.is_empty());
    let emails = [("pessoal", p.email)].into_iter().filter(|(_, a)| !a.is_empty());
    Contact {
        id: p.id.to_string(),
        first_name: p.first.to_string(),
        last_name: p.last.to_string(),
        company: p.company.to_string(),
        phones: phones.map(|(kind, number)| Phone { kind: kind.to_string(), number: number.to_string() }).collect(),
        emails: emails.map(|(kind, address)| Email { kind: kind.to_string(), address: address.to_string() }).collect(),
        birthday: p.birthday.to_string(),
        notes: String::new(),
        photo: String::new(),
        favorite: p.favorite,
    }
}

/// Contatos inventados para o modo demo.
pub fn demo_contacts() -> Vec<Contact> {
    let mut contacts: Vec<Contact> = DEMO.iter().map(build_demo_contact).collect();
    // Um contato com mais de um número e observações, para o cartão.
    if let Some(agata) = contacts.first_mut() {
        agata.phones.push(Phone { kind: "comercial".into(), number: "(67) 3321-0000".into() });
        agata.notes = "Prefere mensagens a ligações.".into();
    }
    // Pizzaria: só o telefone fixo.
    if let Some(pizzaria) = contacts.last_mut() {
        pizzaria.phones.push(Phone { kind: "comercial".into(), number: "(67) 3025-4040".into() });
    }
    contacts
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn expand_home_replaces_the_tilde() {
        assert_eq!(expand_home("~/Documentos/a.vcf", "/home/u"), PathBuf::from("/home/u/Documentos/a.vcf"));
        assert_eq!(expand_home("~", "/home/u"), PathBuf::from("/home/u"));
        assert_eq!(expand_home(" /tmp/a.vcf ", "/home/u"), PathBuf::from("/tmp/a.vcf"));
        assert_eq!(expand_home("~ana/a.vcf", "/home/u"), PathBuf::from("~ana/a.vcf"));
    }

    #[test]
    fn parse_user_dir_reads_the_xdg_file() {
        let text = "# comentário\nXDG_DESKTOP_DIR=\"$HOME/Área de trabalho\"\nXDG_DOCUMENTS_DIR=\"$HOME/Documentos\"\n";
        assert_eq!(parse_user_dir(text, "XDG_DOCUMENTS_DIR", "/home/u"), Some(PathBuf::from("/home/u/Documentos")));
        assert_eq!(
            parse_user_dir("XDG_DOCUMENTS_DIR=\"/dados/docs\"", "XDG_DOCUMENTS_DIR", "/home/u"),
            Some(PathBuf::from("/dados/docs"))
        );
        assert_eq!(parse_user_dir(text, "XDG_MUSIC_DIR", "/home/u"), None);
        assert_eq!(parse_user_dir("XDG_DOCUMENTS_DIR=\"\"", "XDG_DOCUMENTS_DIR", "/home/u"), None);
    }

    #[test]
    fn write_atomic_replaces_the_file_and_leaves_no_temporary() {
        let dir = std::env::temp_dir().join(format!("mosaic-people-test-{}-{}", std::process::id(), next_id()));
        let path = dir.join("sub").join("contacts.json");
        write_atomic(&path, "primeiro").unwrap();
        write_atomic(&path, "segundo").unwrap();
        assert_eq!(fs::read_to_string(&path).unwrap(), "segundo");
        let names: Vec<_> = fs::read_dir(path.parent().unwrap()).unwrap().map(|e| e.unwrap().file_name()).collect();
        assert_eq!(names, ["contacts.json"]);
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn next_id_never_repeats() {
        let a = next_id();
        let b = next_id();
        assert_ne!(a, b);
    }

    #[test]
    fn demo_contacts_are_valid_and_unique() {
        let contacts = demo_contacts();
        assert!(contacts.len() >= 10);
        let mut ids: Vec<&str> = contacts.iter().map(|c| c.id.as_str()).collect();
        ids.sort_unstable();
        ids.dedup();
        assert_eq!(ids.len(), contacts.len());
        assert!(contacts.iter().all(|c| !c.id.is_empty()));
        assert!(contacts.iter().any(|c| c.first_name.starts_with('Á')));
        assert!(contacts.iter().any(|c| c.favorite));
        // O demo também passa pelo contrato do arquivo.
        assert_eq!(contact::parse_book(&contact::serialize_book(&contacts)), Ok(contacts));
    }

    #[test]
    fn demo_store_never_writes() {
        let store = Store::open(true);
        assert!(store.is_demo());
        assert!(!store.contacts.is_empty());
        assert!(store.save_contacts().is_ok());
        assert!(store.save_recent().is_ok());
    }
}
