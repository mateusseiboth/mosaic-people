//! Nome de exibição, ordem da lista com os grupos por letra e busca.

use std::cmp::Ordering;

use serde::Serialize;

use crate::contact::Contact;
use crate::text::{letter_of, normalize_text, only_digits};

/// Contato sem nome, empresa, telefone nem email.
pub const UNNAMED: &str = "sem nome";

/// Por qual nome a lista é ordenada ("ordenar por" nas configurações).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SortBy {
    #[default]
    FirstName,
    LastName,
}

impl SortBy {
    /// "first" ou "last", como a tela guarda.
    pub fn parse(value: &str) -> Self {
        match value {
            "last" => Self::LastName,
            _ => Self::FirstName,
        }
    }
}

/// Como o nome aparece ("exibir como" nas configurações).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum NameOrder {
    /// "Ana Ribeiro"
    #[default]
    FirstLast,
    /// "Ribeiro, Ana"
    LastFirst,
}

impl NameOrder {
    /// "first_last" ou "last_first", como a tela guarda.
    pub fn parse(value: &str) -> Self {
        match value {
            "last_first" => Self::LastFirst,
            _ => Self::FirstLast,
        }
    }
}

/// Uma linha das listas da tela.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ContactRow {
    pub id: String,
    pub name: String,
    pub letter: String,
    pub photo: String,
    pub favorite: bool,
}

/// Junta dois nomes com o separador só quando os dois existem.
fn join_names(a: &str, separator: &str, b: &str) -> String {
    let (a, b) = (a.trim(), b.trim());
    match (a.is_empty(), b.is_empty()) {
        (false, false) => format!("{a}{separator}{b}"),
        (false, true) => a.to_string(),
        (true, _) => b.to_string(),
    }
}

/// Empresa, primeiro telefone ou primeiro email; "" se não houver nada.
fn fallback_name(contact: &Contact) -> &str {
    let phone = contact.phones.iter().map(|p| p.number.trim()).find(|n| !n.is_empty());
    let email = contact.emails.iter().map(|e| e.address.trim()).find(|a| !a.is_empty());
    [Some(contact.company.trim()), phone, email]
        .into_iter()
        .flatten()
        .find(|s| !s.is_empty())
        .unwrap_or_default()
}

fn or_fallback(name: String, contact: &Contact) -> String {
    if name.is_empty() {
        return fallback_name(contact).to_string();
    }
    name
}

/// O nome que a tela mostra. Sem nome: empresa, telefone, email ou "sem nome".
pub fn display_name(contact: &Contact, order: NameOrder) -> String {
    let name = match order {
        NameOrder::FirstLast => join_names(&contact.first_name, " ", &contact.last_name),
        NameOrder::LastFirst => join_names(&contact.last_name, ", ", &contact.first_name),
    };
    let shown = or_fallback(name, contact);
    if shown.is_empty() {
        return UNNAMED.to_string();
    }
    shown
}

/// Chave de ordenação, sem acento e em minúsculas. Vazia quando o contato
/// não tem nada que o identifique.
pub fn sort_key(contact: &Contact, sort_by: SortBy) -> String {
    let name = match sort_by {
        SortBy::FirstName => join_names(&contact.first_name, " ", &contact.last_name),
        SortBy::LastName => join_names(&contact.last_name, " ", &contact.first_name),
    };
    normalize_text(&or_fallback(name, contact))
}

pub fn build_row(contact: &Contact, sort_by: SortBy, order: NameOrder) -> ContactRow {
    ContactRow {
        id: contact.id.clone(),
        name: display_name(contact, order),
        letter: letter_of(&sort_key(contact, sort_by)),
        photo: contact.photo.clone(),
        favorite: contact.favorite,
    }
}

/// "#" antes de "a".."z".
fn compare_letters(a: &str, b: &str) -> Ordering {
    (a != "#", a).cmp(&(b != "#", b))
}

/// Linhas em ordem alfabética: primeiro o grupo "#", depois "a".."z";
/// dentro do grupo, pela chave sem acento.
pub fn build_rows<'a>(contacts: impl IntoIterator<Item = &'a Contact>, sort_by: SortBy, order: NameOrder) -> Vec<ContactRow> {
    let mut keyed: Vec<(String, ContactRow)> =
        contacts.into_iter().map(|c| (sort_key(c, sort_by), build_row(c, sort_by, order))).collect();
    keyed.sort_by(|(key_a, a), (key_b, b)| {
        compare_letters(&a.letter, &b.letter)
            .then_with(|| key_a.cmp(key_b))
            .then_with(|| a.name.cmp(&b.name))
            .then_with(|| a.id.cmp(&b.id))
    });
    keyed.into_iter().map(|(_, row)| row).collect()
}

/// Nome, empresa e emails, sem acento.
fn searchable_text(contact: &Contact) -> String {
    let emails = contact.emails.iter().map(|e| e.address.as_str());
    let fields = [contact.first_name.as_str(), contact.last_name.as_str(), contact.company.as_str()];
    normalize_text(&fields.into_iter().chain(emails).collect::<Vec<_>>().join(" "))
}

fn is_number_match(word: &str, phone_digits: &[String]) -> bool {
    let wanted = only_digits(word);
    !wanted.is_empty() && phone_digits.iter().any(|digits| digits.contains(&wanted))
}

/// Cada palavra da busca aparece no nome, na empresa ou no email (sem
/// acento), ou, se tiver algarismos, num dos telefones.
pub fn matches_query(contact: &Contact, query: &str) -> bool {
    let query = normalize_text(query);
    let text = searchable_text(contact);
    let phone_digits: Vec<String> = contact.phones.iter().map(|p| only_digits(&p.number)).collect();
    query.split_whitespace().all(|word| text.contains(word) || is_number_match(word, &phone_digits))
}

pub fn find_rows(contacts: &[Contact], query: &str, sort_by: SortBy, order: NameOrder) -> Vec<ContactRow> {
    build_rows(contacts.iter().filter(|c| matches_query(c, query)), sort_by, order)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::contact::{Email, Phone};

    fn person(id: &str, first: &str, last: &str) -> Contact {
        Contact { id: id.into(), first_name: first.into(), last_name: last.into(), ..Contact::default() }
    }

    fn with_phone(mut c: Contact, number: &str) -> Contact {
        c.phones.push(Phone { kind: "celular".into(), number: number.into() });
        c
    }

    fn names(rows: &[ContactRow]) -> Vec<&str> {
        rows.iter().map(|r| r.name.as_str()).collect()
    }

    fn letters(rows: &[ContactRow]) -> Vec<&str> {
        rows.iter().map(|r| r.letter.as_str()).collect()
    }

    #[test]
    fn options_parse_with_safe_defaults() {
        assert_eq!(SortBy::parse("last"), SortBy::LastName);
        assert_eq!(SortBy::parse("first"), SortBy::FirstName);
        assert_eq!(SortBy::parse("?"), SortBy::FirstName);
        assert_eq!(NameOrder::parse("last_first"), NameOrder::LastFirst);
        assert_eq!(NameOrder::parse("first_last"), NameOrder::FirstLast);
        assert_eq!(NameOrder::parse(""), NameOrder::FirstLast);
    }

    #[test]
    fn display_name_follows_the_chosen_order() {
        let ana = person("1", "Ana", "Ribeiro");
        assert_eq!(display_name(&ana, NameOrder::FirstLast), "Ana Ribeiro");
        assert_eq!(display_name(&ana, NameOrder::LastFirst), "Ribeiro, Ana");
    }

    #[test]
    fn display_name_with_only_one_name_has_no_comma() {
        assert_eq!(display_name(&person("1", "Ana", ""), NameOrder::LastFirst), "Ana");
        assert_eq!(display_name(&person("1", "", "Ribeiro"), NameOrder::LastFirst), "Ribeiro");
        assert_eq!(display_name(&person("1", " Ana ", " "), NameOrder::FirstLast), "Ana");
    }

    #[test]
    fn display_name_falls_back_to_company_phone_email() {
        let company = Contact { company: "Pizzaria Bella".into(), ..with_phone(Contact::default(), "123") };
        assert_eq!(display_name(&company, NameOrder::FirstLast), "Pizzaria Bella");

        let phone = with_phone(Contact::default(), "(67) 3321-0000");
        assert_eq!(display_name(&phone, NameOrder::FirstLast), "(67) 3321-0000");

        let email = Contact {
            emails: vec![Email { kind: "outro".into(), address: "x@exemplo.com".into() }],
            ..Contact::default()
        };
        assert_eq!(display_name(&email, NameOrder::LastFirst), "x@exemplo.com");

        assert_eq!(display_name(&Contact::default(), NameOrder::FirstLast), UNNAMED);
    }

    #[test]
    fn sort_key_has_no_accents_and_follows_sort_by() {
        let agata = person("1", "Ágata", "Moreira");
        assert_eq!(sort_key(&agata, SortBy::FirstName), "agata moreira");
        assert_eq!(sort_key(&agata, SortBy::LastName), "moreira agata");
        assert_eq!(sort_key(&Contact::default(), SortBy::FirstName), "");
    }

    #[test]
    fn build_rows_sorts_accented_names_with_their_letter() {
        let contacts = vec![
            person("b", "Bruno", "Tavares"),
            person("e2", "Érica", "Sato"),
            person("a3", "Ana", "Ribeiro"),
            Contact { id: "p".into(), company: "123 Pizzaria".into(), ..Contact::default() },
            person("a1", "Ágata", "Moreira"),
            person("e1", "Eduardo", "Prado"),
            person("a2", "Álvaro", "Nunes"),
        ];
        let rows = build_rows(&contacts, SortBy::FirstName, NameOrder::FirstLast);
        assert_eq!(
            names(&rows),
            ["123 Pizzaria", "Ágata Moreira", "Álvaro Nunes", "Ana Ribeiro", "Bruno Tavares", "Eduardo Prado", "Érica Sato"]
        );
        assert_eq!(letters(&rows), ["#", "a", "a", "a", "b", "e", "e"]);
    }

    #[test]
    fn build_rows_by_last_name_regroups_and_renames() {
        let contacts = vec![person("1", "Ana", "Ribeiro"), person("2", "Bruno", "Tavares"), person("3", "Ágata", "Moreira")];
        let rows = build_rows(&contacts, SortBy::LastName, NameOrder::LastFirst);
        assert_eq!(names(&rows), ["Moreira, Ágata", "Ribeiro, Ana", "Tavares, Bruno"]);
        assert_eq!(letters(&rows), ["m", "r", "t"]);
    }

    #[test]
    fn build_rows_by_last_name_uses_first_name_when_there_is_no_last_name() {
        let contacts = vec![person("1", "Zélia", ""), person("2", "Ana", "Borges")];
        let rows = build_rows(&contacts, SortBy::LastName, NameOrder::FirstLast);
        assert_eq!(names(&rows), ["Ana Borges", "Zélia"]);
        assert_eq!(letters(&rows), ["b", "z"]);
    }

    #[test]
    fn build_rows_puts_unnamed_contacts_under_hash() {
        let rows = build_rows(&[Contact { id: "x".into(), ..Contact::default() }], SortBy::FirstName, NameOrder::FirstLast);
        assert_eq!(names(&rows), [UNNAMED]);
        assert_eq!(letters(&rows), ["#"]);
    }

    #[test]
    fn build_rows_keeps_id_photo_and_favorite() {
        let c = Contact { photo: "/f.jpg".into(), favorite: true, ..person("id9", "Ana", "") };
        let rows = build_rows(&[c], SortBy::FirstName, NameOrder::FirstLast);
        assert_eq!(
            rows,
            [ContactRow { id: "id9".into(), name: "Ana".into(), letter: "a".into(), photo: "/f.jpg".into(), favorite: true }]
        );
    }

    #[test]
    fn build_rows_is_stable_for_equal_names() {
        let contacts = vec![person("2", "Ana", ""), person("1", "Ana", "")];
        let rows = build_rows(&contacts, SortBy::FirstName, NameOrder::FirstLast);
        let ids: Vec<&str> = rows.iter().map(|r| r.id.as_str()).collect();
        assert_eq!(ids, ["1", "2"]);
    }

    #[test]
    fn matches_query_ignores_accents_and_case() {
        let agata = Contact { company: "Ateliê".into(), ..person("1", "Ágata", "Moreira") };
        assert!(matches_query(&agata, "agata"));
        assert!(matches_query(&agata, "MOREIRA"));
        assert!(matches_query(&agata, "ágata mor"));
        assert!(matches_query(&agata, "atelie"));
        assert!(!matches_query(&agata, "joão"));
        assert!(!matches_query(&agata, "agata silva"));
    }

    #[test]
    fn matches_query_finds_numbers_and_emails() {
        let c = Contact {
            emails: vec![Email { kind: "pessoal".into(), address: "ana@exemplo.com.br".into() }],
            ..with_phone(person("1", "Ana", ""), "(67) 99988-1234")
        };
        assert!(matches_query(&c, "99988"));
        assert!(matches_query(&c, "99988-12"));
        assert!(matches_query(&c, "exemplo"));
        assert!(!matches_query(&c, "5555"));
    }

    #[test]
    fn matches_query_with_empty_query_matches_everyone() {
        assert!(matches_query(&Contact::default(), ""));
        assert!(matches_query(&Contact::default(), "   "));
    }

    #[test]
    fn find_rows_filters_and_sorts() {
        let contacts = vec![person("1", "Bruna", "Lima"), person("2", "Ana", "Lima"), person("3", "Caio", "Souza")];
        let rows = find_rows(&contacts, "lima", SortBy::FirstName, NameOrder::FirstLast);
        assert_eq!(names(&rows), ["Ana Lima", "Bruna Lima"]);
    }
}
