//! Ações que abrem outros apps. Contrato de linha de comando:
//!
//! - ligar: `mosaic-phone --call <número>` (app Telefone, org.mosaic.Phone)
//! - SMS: `mosaic-messaging --to <número>` (app Mensagens, org.mosaic.Messaging)
//! - email: `xdg-open mailto:<endereço>`
//! - compartilhar: `xdg-open mailto:?subject=<nome>&body=<cartão em texto>`
//!
//! O número vai só com "+", algarismos, "*" e "#".
//!
//! Fixar no Início: um pedido em `~/.cache/mosaic/pins/contact-<id>.json`
//! (`{"title","icon","exec","back"}`, contrato do mosaic-shell); o bloco
//! abre `mosaic-people --contact <id>`.

use crate::contact::Contact;
use crate::naming::{NameOrder, display_name};
use crate::text::{dialable_number, percent_encode};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Launch {
    pub program: &'static str,
    pub args: Vec<String>,
    /// Texto para o usuário se o programa não abrir.
    pub failure: &'static str,
}

/// Número que dá para discar, ou `None`.
fn dialable(number: &str) -> Option<String> {
    let dialable = dialable_number(number);
    (!dialable.trim_start_matches('+').is_empty()).then_some(dialable)
}

pub fn build_call(number: &str) -> Option<Launch> {
    let number = dialable(number)?;
    Some(Launch {
        program: "mosaic-phone",
        args: vec!["--call".to_string(), number],
        failure: "Não foi possível abrir o Telefone.",
    })
}

pub fn build_sms(number: &str) -> Option<Launch> {
    let number = dialable(number)?;
    Some(Launch {
        program: "mosaic-messaging",
        args: vec!["--to".to_string(), number],
        failure: "Não foi possível abrir o Mensagens.",
    })
}

fn build_mailto(url: String) -> Launch {
    Launch { program: "xdg-open", args: vec![url], failure: "Não foi possível abrir o email." }
}

pub fn build_email(address: &str) -> Option<Launch> {
    let address = address.trim();
    (!address.is_empty()).then(|| build_mailto(format!("mailto:{address}")))
}

/// Email com o contato em texto, para compartilhar.
pub fn build_share(contact: &Contact) -> Launch {
    let subject = percent_encode(&display_name(contact, NameOrder::FirstLast));
    let body = percent_encode(&build_card_text(contact));
    build_mailto(format!("mailto:?subject={subject}&body={body}"))
}

/// O contato em texto: nome, empresa, telefones, emails.
pub fn build_card_text(contact: &Contact) -> String {
    let company = contact.company.trim();
    let phones = contact.phones.iter().map(|p| format!("{}: {}", p.kind, p.number));
    let emails = contact.emails.iter().map(|e| format!("{}: {}", e.kind, e.address));
    std::iter::once(display_name(contact, NameOrder::FirstLast))
        .chain((!company.is_empty()).then(|| company.to_string()))
        .chain(phones)
        .chain(emails)
        .collect::<Vec<_>>()
        .join("\n")
}

/// O pedido de bloco no Início para um contato: nome, foto (se houver),
/// abrir o cartão, e o primeiro telefone no verso.
pub fn build_pin(contact: &Contact, order: NameOrder) -> serde_json::Value {
    let icon = if contact.photo.is_empty() { String::new() } else { format!("file://{}", contact.photo) };
    let back: Vec<String> = contact.phones.first().map(|p| vec![p.kind.clone(), p.number.clone()]).unwrap_or_default();
    serde_json::json!({
        "title": display_name(contact, order),
        "icon": icon,
        "exec": format!("mosaic-people --contact {}", contact.id),
        "back": back,
    })
}

/// Nome do arquivo do pedido (só caracteres seguros para um nome de arquivo).
pub fn build_pin_name(contact_id: &str) -> String {
    let safe: String = contact_id.chars().map(|c| if c.is_ascii_alphanumeric() || c == '-' { c } else { '_' }).collect();
    format!("contact-{safe}")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::contact::{Email, Phone};

    fn pin_contact() -> Contact {
        Contact {
            id: "c1".into(),
            first_name: "Ana".into(),
            last_name: "Souza".into(),
            phones: vec![Phone { kind: "celular".into(), number: "(67) 99123-4567".into() }],
            ..Default::default()
        }
    }

    #[test]
    fn build_pin_opens_the_card_and_shows_the_first_phone() {
        let pin = build_pin(&pin_contact(), NameOrder::FirstLast);
        assert_eq!(pin["title"], "Ana Souza");
        assert_eq!(pin["exec"], "mosaic-people --contact c1");
        assert_eq!(pin["icon"], "");
        assert_eq!(pin["back"], serde_json::json!(["celular", "(67) 99123-4567"]));
    }

    #[test]
    fn build_pin_uses_the_photo_when_there_is_one() {
        let contact = Contact { photo: "/home/u/ana.jpg".into(), phones: vec![], ..pin_contact() };
        let pin = build_pin(&contact, NameOrder::FirstLast);
        assert_eq!(pin["icon"], "file:///home/u/ana.jpg");
        assert_eq!(pin["back"], serde_json::json!([]));
    }

    #[test]
    fn build_pin_name_is_a_safe_file_name() {
        assert_eq!(build_pin_name("demo-agata"), "contact-demo-agata");
        assert_eq!(build_pin_name("../x y"), "contact-___x_y");
    }

    #[test]
    fn build_call_runs_the_phone_app_with_a_dialable_number() {
        let launch = build_call(" (67) 99988-1234 ").unwrap();
        assert_eq!(launch.program, "mosaic-phone");
        assert_eq!(launch.args, ["--call", "67999881234"]);
        assert!(!launch.failure.is_empty());
    }

    #[test]
    fn build_sms_runs_messaging_with_the_number() {
        let launch = build_sms("+55 67 9999-0000").unwrap();
        assert_eq!(launch.program, "mosaic-messaging");
        assert_eq!(launch.args, ["--to", "+556799990000"]);
    }

    #[test]
    fn build_email_opens_a_mailto_link() {
        let launch = build_email(" ana@exemplo.com.br ").unwrap();
        assert_eq!(launch.program, "xdg-open");
        assert_eq!(launch.args, ["mailto:ana@exemplo.com.br"]);
    }

    #[test]
    fn nothing_to_call_or_write_means_no_launch() {
        assert_eq!(build_call("sem número"), None);
        assert_eq!(build_sms(""), None);
        assert_eq!(build_email("   "), None);
    }

    fn ana() -> Contact {
        Contact {
            first_name: "Ana".into(),
            last_name: "Ribeiro".into(),
            company: "Ateliê".into(),
            phones: vec![Phone { kind: "celular".into(), number: "(67) 99988-1234".into() }],
            emails: vec![Email { kind: "pessoal".into(), address: "ana@exemplo.com.br".into() }],
            ..Contact::default()
        }
    }

    #[test]
    fn build_card_text_lists_name_company_phones_and_emails() {
        assert_eq!(build_card_text(&ana()), "Ana Ribeiro\nAteliê\ncelular: (67) 99988-1234\npessoal: ana@exemplo.com.br");
        let bare = Contact { first_name: "Bruno".into(), ..Contact::default() };
        assert_eq!(build_card_text(&bare), "Bruno");
    }

    #[test]
    fn build_share_encodes_subject_and_body() {
        let launch = build_share(&ana());
        assert_eq!(launch.program, "xdg-open");
        assert_eq!(
            launch.args,
            ["mailto:?subject=Ana%20Ribeiro&body=Ana%20Ribeiro%0AAteli%C3%AA%0Acelular%3A%20%2867%29%2099988-1234%0Apessoal%3A%20ana%40exemplo.com.br"]
        );
    }

    #[test]
    fn failure_messages_have_no_dash() {
        let launches = [build_call("1"), build_sms("1"), build_email("a@b.c"), Some(build_share(&ana()))];
        for launch in launches.into_iter().flatten() {
            assert!(!launch.failure.contains('—'));
        }
    }
}
