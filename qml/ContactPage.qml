import QtQuick
import Mosaic.Controls

// Cartão do contato: o nome grande, "perfil", a foto e as ações em lista
// (ligar, SMS, email), aniversário e observações. Barra: editar, fixar,
// compartilhar; no menu, excluir.
Page {
    id: page

    property var people
    property string contactId

    // Relido quando a lista muda (depois de editar ou fixar).
    readonly property var contact: {
        if (!people) return {}
        people.contactsJson
        return JSON.parse(people.findContact(contactId))
    }
    readonly property bool favorite: !!contact.favorite

    readonly property var months: ["janeiro", "fevereiro", "março", "abril", "maio", "junho", "julho",
                                   "agosto", "setembro", "outubro", "novembro", "dezembro"]
    readonly property var callTitles: ({
        celular: "ligar para celular", residencial: "ligar para casa", comercial: "ligar para trabalho", outro: "ligar"
    })
    // Telefone fixo não recebe SMS.
    readonly property var smsKinds: ({ celular: true, outro: true })

    // "1990-03-15" → "15 de março de 1990"
    function formatBirthday(iso) {
        const [year, month, day] = iso.split("-").map(Number)
        return day + " de " + months[month - 1] + " de " + year
    }

    // Uma linha por ação, na ordem do telefone: ligar, SMS, email, depois o resto.
    readonly property var actions: {
        const c = contact
        const phones = c.phones || []
        const emails = c.emails || []
        const calls = phones.map(p => ({ title: callTitles[p.kind] || "ligar", subtitle: p.number, kind: "call", value: p.number }))
        const sms = phones.filter(p => smsKinds[p.kind]).map(p => ({ title: "enviar SMS", subtitle: p.number, kind: "sms", value: p.number }))
        const mails = emails.map(e => ({ title: "enviar email", subtitle: e.address, kind: "email", value: e.address }))
        const info = [
            { title: "empresa", subtitle: c.company || "", kind: "info" },
            { title: "aniversário", subtitle: c.birthday ? formatBirthday(c.birthday) : "", kind: "info" },
            { title: "observações", subtitle: c.notes || "", kind: "info" },
        ].filter(i => i.subtitle.length > 0)
        return calls.concat(sms, mails, info)
    }

    readonly property var runners: ({
        call: v => page.people.callNumber(v),
        sms: v => page.people.sendSms(v),
        email: v => page.people.sendEmail(v),
        info: v => {}
    })

    function edit() {
        page.stack.push(Qt.resolvedUrl("EditPage.qml"), { people: page.people, contactId: page.contactId })
    }
    function remove() {
        people.deleteContacts(JSON.stringify([contactId]))
        page.stack.pop()
    }

    Component.onCompleted: if (people) people.openContact(contactId)

    Rectangle { anchors.fill: parent; color: Theme.background }

    Flickable {
        anchors { fill: parent; bottomMargin: 64.8 }
        contentHeight: content.height + Theme.pageMargin
        clip: true

        Column {
            id: content
            x: Theme.pageMargin
            width: parent.width - Theme.pageMargin * 2

            Item { width: 1; height: Theme.margin }

            Text {
                width: parent.width
                text: page.contact.display_name || ""
                wrapMode: Text.Wrap
                maximumLineCount: 2
                elide: Text.ElideRight
                color: Theme.foreground
                font.family: Theme.fontFamily
                font.pixelSize: Theme.fontExtraLarge
                font.weight: Font.Light
            }

            // Cabeçalho da única página do cartão, como no pivot.
            Text {
                x: -2
                text: "perfil"
                color: Theme.foreground
                font.family: Theme.fontFamily
                font.pixelSize: Theme.fontPivotHeader
                font.weight: Font.Light
            }

            Item { width: 1; height: Theme.margin }

            Avatar {
                width: 173
                height: 173
                iconSize: 86
                source: page.contact.photo || ""
            }

            Item { width: 1; height: Theme.margin * 1.5 }

            Repeater {
                model: page.actions
                delegate: ActionRow {
                    required property var modelData
                    // Not `content.width`: inside a Tilt, `content` is Tilt's own property.
                    width: parent ? parent.width : 0
                    title: modelData.title
                    subtitle: modelData.subtitle
                    interactive: modelData.kind !== "info"
                    wrap: modelData.kind === "info"
                    onClicked: page.runners[modelData.kind](modelData.value)
                }
            }
        }
    }

    AppBar {
        buttons: [
            AppBarButton { icon: "edit"; text: "editar"; onClicked: page.edit() },
            AppBarButton {
                icon: page.favorite ? "pin_off" : "pin"
                text: page.favorite ? "desafixar" : "fixar"
                onClicked: page.people.setFavorite(page.contactId, !page.favorite)
            },
            AppBarButton { icon: "share"; text: "compartilhar"; onClicked: page.people.shareContact(page.contactId) }
        ]
        menuItems: [
            AppBarMenuItem { text: "excluir"; onTriggered: confirm.show() }
        ]
    }

    MessageBox {
        id: confirm
        title: "Excluir contato?"
        message: (page.contact.display_name || "") + " será excluído deste telefone."
        buttons: ["excluir", "cancelar"]
        onClosed: (i) => { if (i === 0) page.remove() }
    }
}
