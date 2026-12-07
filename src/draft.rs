//! O que a tela de edição manda salvar: vira um contato limpo ou um erro
//! que a tela mostra.

use serde::Deserialize;

use crate::contact::{Contact, Email, Phone, normalize_email_kind, normalize_phone_kind};
use crate::date::parse_date;

/// Formulário da tela de edição, como JSON. `birthday` é o que foi digitado.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
pub struct Draft {
    pub id: String,
    pub first_name: String,
    pub last_name: String,
    pub company: String,
    pub phones: Vec<Phone>,
    pub emails: Vec<Email>,
    pub birthday: String,
    pub notes: String,
    pub photo: String,
    pub favorite: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DraftError {
    Unreadable,
    Empty,
    InvalidBirthday,
}

impl DraftError {
    /// Texto para o usuário.
    pub fn message(self) -> &'static str {
        match self {
            Self::Unreadable => "Não foi possível salvar o contato.",
            Self::Empty => "Informe um nome, um telefone ou um email.",
            Self::InvalidBirthday => "Data de aniversário inválida. Use dd/mm/aaaa.",
        }
    }
}

/// Lê o JSON da tela.
pub fn parse_draft(json: &str) -> Result<Draft, DraftError> {
    serde_json::from_str(json).map_err(|_| DraftError::Unreadable)
}

fn clean_phone(phone: Phone) -> Option<Phone> {
    let number = phone.number.trim();
    (!number.is_empty()).then(|| Phone { kind: normalize_phone_kind(&phone.kind).to_string(), number: number.to_string() })
}

fn clean_email(email: Email) -> Option<Email> {
    let address = email.address.trim();
    (!address.is_empty()).then(|| Email { kind: normalize_email_kind(&email.kind).to_string(), address: address.to_string() })
}

/// Vazio fica vazio; o resto precisa ser uma data que existe.
fn parse_birthday(input: &str) -> Result<String, DraftError> {
    if input.trim().is_empty() {
        return Ok(String::new());
    }
    parse_date(input).ok_or(DraftError::InvalidBirthday)
}

/// Sem nada que identifique o contato na lista.
fn is_blank(contact: &Contact) -> bool {
    [&contact.first_name, &contact.last_name, &contact.company].iter().all(|s| s.is_empty())
        && contact.phones.is_empty()
        && contact.emails.is_empty()
}

/// Contato pronto para gravar: textos aparados, telefones e emails vazios
/// descartados, tipos conhecidos, aniversário em AAAA-MM-DD e um id novo
/// para quem não tem.
pub fn build_contact(draft: Draft, new_id: impl FnOnce() -> String) -> Result<Contact, DraftError> {
    let birthday = parse_birthday(&draft.birthday)?;
    let mut contact = Contact {
        id: draft.id.trim().to_string(),
        first_name: draft.first_name.trim().to_string(),
        last_name: draft.last_name.trim().to_string(),
        company: draft.company.trim().to_string(),
        phones: draft.phones.into_iter().filter_map(clean_phone).collect(),
        emails: draft.emails.into_iter().filter_map(clean_email).collect(),
        birthday,
        notes: draft.notes.trim().to_string(),
        photo: draft.photo.trim().to_string(),
        favorite: draft.favorite,
    };
    if is_blank(&contact) {
        return Err(DraftError::Empty);
    }
    if contact.id.is_empty() {
        contact.id = new_id();
    }
    Ok(contact)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn draft() -> Draft {
        Draft { first_name: "Ana".into(), ..Draft::default() }
    }

    fn new_id() -> String {
        "novo".into()
    }

    #[test]
    fn build_contact_trims_text_and_drops_empty_entries() {
        let d = Draft {
            first_name: "  Ana ".into(),
            last_name: " Ribeiro".into(),
            company: " ".into(),
            phones: vec![
                Phone { kind: "celular".into(), number: " (67) 99988-1234 ".into() },
                Phone { kind: "residencial".into(), number: "   ".into() },
            ],
            emails: vec![
                Email { kind: "pessoal".into(), address: "".into() },
                Email { kind: "comercial".into(), address: " ana@exemplo.com ".into() },
            ],
            notes: " vizinha \n".into(),
            ..Draft::default()
        };
        let c = build_contact(d, new_id).unwrap();
        assert_eq!(c.first_name, "Ana");
        assert_eq!(c.last_name, "Ribeiro");
        assert_eq!(c.company, "");
        assert_eq!(c.phones, vec![Phone { kind: "celular".into(), number: "(67) 99988-1234".into() }]);
        assert_eq!(c.emails, vec![Email { kind: "comercial".into(), address: "ana@exemplo.com".into() }]);
        assert_eq!(c.notes, "vizinha");
    }

    #[test]
    fn build_contact_normalizes_kinds() {
        let d = Draft {
            phones: vec![Phone { kind: "fax".into(), number: "1".into() }],
            emails: vec![Email { kind: "".into(), address: "a@b.c".into() }],
            ..draft()
        };
        let c = build_contact(d, new_id).unwrap();
        assert_eq!(c.phones[0].kind, "outro");
        assert_eq!(c.emails[0].kind, "outro");
    }

    #[test]
    fn build_contact_converts_the_birthday() {
        let c = build_contact(Draft { birthday: "15/03/1990".into(), ..draft() }, new_id).unwrap();
        assert_eq!(c.birthday, "1990-03-15");
        let c = build_contact(Draft { birthday: " ".into(), ..draft() }, new_id).unwrap();
        assert_eq!(c.birthday, "");
    }

    #[test]
    fn build_contact_rejects_an_impossible_birthday() {
        let result = build_contact(Draft { birthday: "31/02/1990".into(), ..draft() }, new_id);
        assert_eq!(result, Err(DraftError::InvalidBirthday));
    }

    #[test]
    fn build_contact_needs_a_name_company_phone_or_email() {
        let only_notes = Draft { notes: "algo".into(), phones: vec![Phone::default()], ..Draft::default() };
        assert_eq!(build_contact(only_notes, new_id), Err(DraftError::Empty));

        let only_company = Draft { company: "Pizzaria".into(), ..Draft::default() };
        assert!(build_contact(only_company, new_id).is_ok());

        let only_phone = Draft { phones: vec![Phone { kind: "celular".into(), number: "190".into() }], ..Draft::default() };
        assert!(build_contact(only_phone, new_id).is_ok());
    }

    #[test]
    fn build_contact_keeps_the_id_or_makes_one() {
        assert_eq!(build_contact(draft(), new_id).unwrap().id, "novo");
        let kept = build_contact(Draft { id: "c1".into(), ..draft() }, new_id).unwrap();
        assert_eq!(kept.id, "c1");
    }

    #[test]
    fn build_contact_keeps_photo_and_favorite() {
        let d = Draft { photo: "/f.jpg".into(), favorite: true, ..draft() };
        let c = build_contact(d, new_id).unwrap();
        assert_eq!(c.photo, "/f.jpg");
        assert!(c.favorite);
    }

    #[test]
    fn parse_draft_reads_what_the_screen_sends() {
        let json = r#"{"id":"","first_name":"Ana","phones":[{"kind":"celular","number":"1"}],"birthday":"15/03/1990"}"#;
        let d = parse_draft(json).unwrap();
        assert_eq!(d.first_name, "Ana");
        assert_eq!(d.phones.len(), 1);
        assert_eq!(d.birthday, "15/03/1990");
        assert_eq!(parse_draft("não é json").unwrap_err(), DraftError::Unreadable);
    }

    #[test]
    fn messages_are_short_and_have_no_dash() {
        for e in [DraftError::Unreadable, DraftError::Empty, DraftError::InvalidBirthday] {
            assert!(!e.message().is_empty());
            assert!(!e.message().contains('—'));
        }
    }
}
