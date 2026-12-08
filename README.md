# mosaic-people

The People (contacts) app of **Mosaic**, a Linux phone shell with the look of Windows Phone 8.1 / 10 Mobile: the "PESSOAS" pivot with the alphabetical list and its letter tiles, the contact card and the new / edit contact page.

| Contatos | Perfil | Editar | Letras |
|---|---|---|---|
| ![Contatos](docs/screenshots/contacts.png) | ![Perfil](docs/screenshots/contact.png) | ![Editar](docs/screenshots/edit.png) | ![Letras](docs/screenshots/jump.png) |

(Screenshots use demo data: `MOSAIC_PEOPLE_DEMO=1 cargo run -- --screenshots=docs/screenshots`.)

## What works

- **contatos**: alphabetical list with accent-outlined letter tiles as group headers ("Ágata" goes under A, names without a letter under #). Tap a letter tile to open the full-screen letter grid and jump. Each contact shows its photo, or an accent square with the person glyph.
- **recentes**: contacts opened or edited lately, newest first (up to 20).
- **favoritos**: contacts pinned with "fixar" on the contact card; "fixar" also puts the contact on Start (a pin request for mosaic-shell in `~/.cache/mosaic/pins/`), and that tile opens the card with `mosaic-people --contact <id>`.
- App bar: "adicionar", "localizar" (search that ignores accents and case; digits match phone numbers), "selecionar" (check boxes, then "excluir"); menu "configurações".
- **configurações**: sort by first or last name, show names as "nome sobrenome" or "sobrenome, nome", import or export a vCard file (`contatos.vcf` in the Documents folder by default; `~/` is accepted).
- **Contact card**: the name in large light type, "perfil", the big photo and the actions as a list: "ligar para celular" (and casa / trabalho), "enviar SMS", "enviar email", then company, birthday and notes. App bar: "editar", "fixar" / "desafixar", "compartilhar" (an email with the contact as text); menu: "excluir".
- **Novo contato / editar contato**: first name, last name, company, "+ telefone" and "+ email" with a type picker in the style of the phone's ListPicker (celular, residencial, comercial, outro / pessoal, comercial, outro), birthday (dd/mm/aaaa), notes. App bar: "salvar" and "cancelar".

Photos are shown when the contact has one, but there is no photo picker yet.

## Files

Contacts live in `~/.local/share/mosaic/contacts.json` (or `$XDG_DATA_HOME/mosaic`), shared with the Phone and Messaging apps. Writes are atomic (temporary file, then rename). The format is fixed:

```json
{
  "version": 1,
  "contacts": [
    {
      "id": "18c3f2a9e01-0",
      "first_name": "Ana",
      "last_name": "Ribeiro",
      "company": "",
      "phones": [{ "kind": "celular", "number": "(67) 99988-1234" }],
      "emails": [{ "kind": "pessoal", "address": "ana@exemplo.com.br" }],
      "birthday": "1990-03-15",
      "notes": "",
      "photo": "",
      "favorite": false
    }
  ]
}
```

- `kind` of a phone: `celular`, `residencial`, `comercial` or `outro`; of an email: `pessoal`, `comercial` or `outro`. Anything else is read as `outro`.
- `birthday`: `AAAA-MM-DD` or `""`. `photo`: an image path or `""`. `favorite`: pinned with "fixar".
- A file with another `version`, or that can't be parsed, is left untouched: the app shows an empty list and saves nothing over it.

The "recentes" list is kept apart, in `people-recent.json` next to it. List preferences are in `~/.config/mosaic/people.ini`.

vCard import and export use vCard 3.0: `FN`, `N`, `ORG`, `TEL;TYPE=CELL|HOME|WORK|VOICE`, `EMAIL;TYPE=INTERNET,HOME|WORK`, `BDAY`, `NOTE`. Import also reads vCard 2.1 style types (`TEL;CELL:`) and skips contacts that are already there (same name and a phone in common). Photos and quoted-printable values are not imported.

## Opening other apps

| Action | Command |
|---|---|
| ligar | `mosaic-phone --call <number>` |
| enviar SMS | `mosaic-messaging --to <number>` |
| enviar email | `xdg-open mailto:<address>` |
| compartilhar | `xdg-open "mailto:?subject=<name>&body=<contact as text>"` |

The number is passed with only a leading `+`, digits, `*` and `#` (`(67) 99988-1234` becomes `67999881234`).

Part of Mosaic — see [mosaic-shell](https://github.com/mateusseiboth/mosaic-shell), [mosaic-controls](https://github.com/mateusseiboth/mosaic-controls), [mosaic-messaging](https://github.com/mateusseiboth/mosaic-messaging), [mosaic-settings](https://github.com/mateusseiboth/mosaic-settings) and [mosaic-greeter](https://github.com/mateusseiboth/mosaic-greeter).

## Building

Needs Rust, Qt 6 (Base, Declarative) and [mosaic-controls](https://github.com/mateusseiboth/mosaic-controls) next to this repository:

```sh
git clone https://github.com/mateusseiboth/mosaic-controls
git clone https://github.com/mateusseiboth/mosaic-people
cd mosaic-people
cargo run                         # your contacts
MOSAIC_PEOPLE_DEMO=1 cargo run    # made-up contacts, nothing is saved
cargo test                        # contacts file, vCard, sorting, search
```

Install `target/release/mosaic-people` in `PATH` and `dist/org.mosaic.People.desktop` in `/usr/share/applications`.

## Not affiliated with Microsoft

Independent project inspired by the Windows Phone design; not affiliated with or endorsed by Microsoft. Windows Phone is a trademark of Microsoft Corporation.

## License

GPL-3.0-or-later. See [LICENSE](LICENSE).
