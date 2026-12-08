//! `People` QML element: as listas da tela como JSON e as ações (salvar,
//! excluir, fixar, ligar, SMS, email, compartilhar, vCard).

#[cxx_qt::bridge]
pub mod qobject {
    unsafe extern "C++" {
        include!("cxx-qt-lib/qstring.h");
        type QString = cxx_qt_lib::QString;

        include!("app_id.h");
        fn set_desktop_file_name(name: &QString);
    }

    #[auto_cxx_name]
    extern "RustQt" {
        #[qobject]
        #[qml_element]
        /// "contatos": [{id, name, letter, photo, favorite}] em ordem alfabética.
        #[qproperty(QString, contacts_json)]
        /// "recentes": mesmas linhas, mais recente primeiro.
        #[qproperty(QString, recent_json)]
        /// "favoritos": os contatos fixados, em ordem alfabética.
        #[qproperty(QString, favorites_json)]
        #[qproperty(bool, demo)]
        /// O arquivo de contatos existe mas não pôde ser lido.
        #[qproperty(bool, broken)]
        type People = super::PeopleRust;

        /// "first" | "last" e "first_last" | "last_first" (configurações).
        #[qinvokable]
        fn set_order(self: Pin<&mut People>, sort_by: &QString, name_order: &QString);

        /// Linhas que casam com a busca, em ordem alfabética.
        #[qinvokable]
        fn find(self: &People, query: &QString) -> QString;

        /// O contato completo, com `display_name` e `birthday_input`
        /// (dd/mm/aaaa); "{}" se não existir.
        #[qinvokable]
        fn find_contact(self: &People, id: &QString) -> QString;

        /// O cartão foi aberto: entra nos recentes.
        #[qinvokable]
        fn open_contact(self: Pin<&mut People>, id: &QString);

        /// Salva o formulário da edição; devolve o id ou "" (e `failed`).
        #[qinvokable]
        fn save_contact(self: Pin<&mut People>, draft: &QString) -> QString;

        /// `ids`: lista JSON de ids.
        #[qinvokable]
        fn delete_contacts(self: Pin<&mut People>, ids: &QString);

        #[qinvokable]
        fn set_favorite(self: Pin<&mut People>, id: &QString, favorite: bool);

        /// `mosaic-phone --call <número>`
        #[qinvokable]
        fn call_number(self: Pin<&mut People>, number: &QString);

        /// `mosaic-messaging --to <número>`
        #[qinvokable]
        fn send_sms(self: Pin<&mut People>, number: &QString);

        /// `xdg-open mailto:<endereço>`
        #[qinvokable]
        fn send_email(self: Pin<&mut People>, address: &QString);

        /// Email com o contato em texto.
        #[qinvokable]
        fn share_contact(self: Pin<&mut People>, id: &QString);

        /// contatos.vcf na pasta Documentos.
        #[qinvokable]
        fn default_vcard_path(self: &People) -> QString;

        #[qinvokable]
        fn import_vcard(self: Pin<&mut People>, path: &QString);

        #[qinvokable]
        fn export_vcard(self: Pin<&mut People>, path: &QString);

        /// Algo que o usuário pediu não deu certo; `message` vai para a tela.
        #[qsignal]
        fn failed(self: Pin<&mut People>, message: &QString);

        #[qsignal]
        fn imported(self: Pin<&mut People>, count: i32);

        #[qsignal]
        fn exported(self: Pin<&mut People>, count: i32);
    }

    impl cxx_qt::Initialize for People {}
}

use core::pin::Pin;
use std::process::Command;

use cxx_qt::CxxQtType;
use cxx_qt_lib::QString;
use serde::Serialize;

use crate::contact::{self, Contact};
use crate::date::format_date_input;
use crate::draft::{build_contact, parse_draft};
use crate::launch::{self, Launch};

/// ~/.cache/mosaic/pins, where the shell looks for tiles to pin.
fn pins_dir() -> std::path::PathBuf {
    let cache = std::env::var("XDG_CACHE_HOME").map(std::path::PathBuf::from).unwrap_or_else(|_| {
        std::path::PathBuf::from(std::env::var("HOME").unwrap_or_default()).join(".cache")
    });
    cache.join("mosaic/pins")
}
use crate::naming::{NameOrder, SortBy, build_rows, display_name, find_rows};
use crate::recent::{self, build_recent_rows};
use crate::store::{self, Store};
use crate::vcard;

const SAVE_FAILED: &str = "Não foi possível salvar os contatos.";
const READ_FAILED: &str = "Não foi possível ler o arquivo.";
const WRITE_FAILED: &str = "Não foi possível gravar o arquivo.";
const DEMO_EXPORT: &str = "No modo de demonstração nada é gravado.";

#[derive(Default)]
pub struct PeopleRust {
    contacts_json: QString,
    recent_json: QString,
    favorites_json: QString,
    demo: bool,
    broken: bool,
    store: Store,
    sort_by: SortBy,
    name_order: NameOrder,
}

/// O que o cartão e a edição recebem.
#[derive(Serialize)]
struct ContactView<'a> {
    #[serde(flatten)]
    contact: &'a Contact,
    display_name: String,
    birthday_input: String,
}

fn to_json<T: Serialize + ?Sized>(value: &T) -> String {
    serde_json::to_string(value).unwrap_or_else(|_| "[]".to_string())
}

fn count_i32(count: usize) -> i32 {
    i32::try_from(count).unwrap_or(i32::MAX)
}

impl cxx_qt::Initialize for qobject::People {
    fn initialize(mut self: Pin<&mut Self>) {
        let demo = std::env::var("MOSAIC_PEOPLE_DEMO").as_deref() == Ok("1");
        let store = Store::open(demo);
        let broken = store.broken;
        self.as_mut().rust_mut().store = store;
        self.as_mut().set_demo(demo);
        self.as_mut().set_broken(broken);
        self.publish();
    }
}

impl qobject::People {
    fn publish(mut self: Pin<&mut Self>) {
        let (sort_by, order) = (self.sort_by, self.name_order);
        let contacts = &self.store.contacts;
        let all = to_json(&build_rows(contacts, sort_by, order));
        let favorites = to_json(&build_rows(contacts.iter().filter(|c| c.favorite), sort_by, order));
        let recent = to_json(&build_recent_rows(contacts, &self.store.recent, sort_by, order));
        self.as_mut().set_contacts_json(QString::from(&all));
        self.as_mut().set_favorites_json(QString::from(&favorites));
        self.as_mut().set_recent_json(QString::from(&recent));
    }

    /// Grava contatos e recentes; avisa a tela se não deu.
    fn save(mut self: Pin<&mut Self>) {
        let contacts = self.store.save_contacts();
        let recent = self.store.save_recent();
        if let Err(e) = contacts.and(recent) {
            eprintln!("mosaic-people: {e}");
            self.as_mut().failed(&QString::from(SAVE_FAILED));
        }
    }

    fn set_order(mut self: Pin<&mut Self>, sort_by: &QString, name_order: &QString) {
        {
            let mut r = self.as_mut().rust_mut();
            r.sort_by = SortBy::parse(&sort_by.to_string());
            r.name_order = NameOrder::parse(&name_order.to_string());
        }
        self.publish();
    }

    fn find(&self, query: &QString) -> QString {
        let rows = find_rows(&self.store.contacts, &query.to_string(), self.sort_by, self.name_order);
        QString::from(&to_json(&rows))
    }

    fn find_contact(&self, id: &QString) -> QString {
        let id = id.to_string();
        let Some(contact) = self.store.contacts.iter().find(|c| c.id == id) else {
            return QString::from("{}");
        };
        let view = ContactView {
            contact,
            display_name: display_name(contact, self.name_order),
            birthday_input: format_date_input(&contact.birthday),
        };
        QString::from(&to_json(&view))
    }

    fn open_contact(mut self: Pin<&mut Self>, id: &QString) {
        let id = id.to_string();
        if !self.store.contacts.iter().any(|c| c.id == id) {
            return;
        }
        recent::touch(&mut self.as_mut().rust_mut().store.recent, &id, store::now());
        if let Err(e) = self.store.save_recent() {
            eprintln!("mosaic-people: {e}");
        }
        self.publish();
    }

    fn save_contact(mut self: Pin<&mut Self>, draft: &QString) -> QString {
        let built = parse_draft(&draft.to_string()).and_then(|d| build_contact(d, store::next_id));
        let contact = match built {
            Ok(contact) => contact,
            Err(e) => {
                self.as_mut().failed(&QString::from(e.message()));
                return QString::default();
            }
        };
        let id = contact.id.clone();
        {
            let mut r = self.as_mut().rust_mut();
            contact::upsert(&mut r.store.contacts, contact);
            recent::touch(&mut r.store.recent, &id, store::now());
        }
        self.as_mut().save();
        self.publish();
        QString::from(&id)
    }

    fn delete_contacts(mut self: Pin<&mut Self>, ids: &QString) {
        let ids: Vec<String> = serde_json::from_str(&ids.to_string()).unwrap_or_default();
        if ids.is_empty() {
            return;
        }
        {
            let mut r = self.as_mut().rust_mut();
            r.store.contacts.retain(|c| !ids.contains(&c.id));
            let store = &mut r.store;
            recent::prune(&mut store.recent, &store.contacts);
        }
        self.as_mut().save();
        self.publish();
    }

    fn set_favorite(mut self: Pin<&mut Self>, id: &QString, favorite: bool) {
        let id = id.to_string();
        {
            let mut r = self.as_mut().rust_mut();
            let Some(contact) = r.store.contacts.iter_mut().find(|c| c.id == id) else {
                return;
            };
            contact.favorite = favorite;
        }
        self.as_mut().save();
        if favorite && !self.store.is_demo() {
            self.request_pin(&id);
        }
        self.publish();
    }

    /// "fixar" also puts the contact on Start, as on the phone (mosaic-shell
    /// picks up ~/.cache/mosaic/pins/<name>.json).
    fn request_pin(&self, id: &str) {
        let Some(contact) = self.store.contacts.iter().find(|c| c.id == id) else { return };
        let pin = launch::build_pin(contact, self.name_order);
        let dir = pins_dir();
        let path = dir.join(format!("{}.json", launch::build_pin_name(id)));
        let tmp = path.with_extension("json.tmp");
        let written = std::fs::create_dir_all(&dir).is_ok()
            && std::fs::write(&tmp, pin.to_string()).is_ok()
            && std::fs::rename(&tmp, &path).is_ok();
        if !written {
            eprintln!("mosaic-people: could not ask to pin {}", path.display());
        }
    }

    /// Abre o outro app sem esperar por ele; o processo é recolhido numa thread.
    fn run(mut self: Pin<&mut Self>, launch: Option<Launch>) {
        let Some(launch) = launch else { return };
        match Command::new(launch.program).args(&launch.args).spawn() {
            Ok(mut child) => {
                std::thread::spawn(move || {
                    let _ = child.wait();
                });
            }
            Err(e) => {
                eprintln!("mosaic-people: {}: {e}", launch.program);
                self.as_mut().failed(&QString::from(launch.failure));
            }
        }
    }

    fn call_number(self: Pin<&mut Self>, number: &QString) {
        self.run(launch::build_call(&number.to_string()));
    }

    fn send_sms(self: Pin<&mut Self>, number: &QString) {
        self.run(launch::build_sms(&number.to_string()));
    }

    fn send_email(self: Pin<&mut Self>, address: &QString) {
        self.run(launch::build_email(&address.to_string()));
    }

    fn share_contact(self: Pin<&mut Self>, id: &QString) {
        let id = id.to_string();
        let share = self.store.contacts.iter().find(|c| c.id == id).map(launch::build_share);
        self.run(share);
    }

    fn default_vcard_path(&self) -> QString {
        QString::from(store::default_vcard_path().to_string_lossy().as_ref())
    }

    fn import_vcard(mut self: Pin<&mut Self>, path: &QString) {
        let path = store::resolve_path(&path.to_string());
        let text = match std::fs::read_to_string(&path) {
            Ok(text) => text,
            Err(e) => {
                eprintln!("mosaic-people: {}: {e}", path.display());
                self.as_mut().failed(&QString::from(READ_FAILED));
                return;
            }
        };
        let incoming = vcard::parse_vcards(&text);
        let added = vcard::merge_imported(&mut self.as_mut().rust_mut().store.contacts, incoming, store::next_id);
        self.as_mut().save();
        self.as_mut().publish();
        self.as_mut().imported(count_i32(added));
    }

    fn export_vcard(mut self: Pin<&mut Self>, path: &QString) {
        if self.store.is_demo() {
            self.as_mut().failed(&QString::from(DEMO_EXPORT));
            return;
        }
        let path = store::resolve_path(&path.to_string());
        let text = vcard::build_vcards(&self.store.contacts);
        if let Err(e) = store::write_atomic(&path, &text) {
            eprintln!("mosaic-people: {}: {e}", path.display());
            self.as_mut().failed(&QString::from(WRITE_FAILED));
            return;
        }
        let count = count_i32(self.store.contacts.len());
        self.as_mut().exported(count);
    }
}
