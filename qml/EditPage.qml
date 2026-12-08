import QtQuick
import Mosaic.Controls

// NOVO CONTATO / EDITAR CONTATO: nome, sobrenome, empresa, telefones e
// emails com o tipo de cada um, aniversário e observações. Barra: salvar
// e cancelar.
Page {
    id: page

    property var people
    // "" para um contato novo.
    property string contactId: ""
    readonly property bool isNew: contactId.length === 0

    // O contato como estava (foto e favorito voltam do jeito que vieram).
    property var original: ({})

    readonly property var phoneKinds: ["celular", "residencial", "comercial", "outro"]
    readonly property var emailKinds: ["pessoal", "comercial", "outro"]

    // {kind, value}
    ListModel { id: phones }
    ListModel { id: emails }

    function load() {
        const c = page.isNew ? {} : JSON.parse(page.people.findContact(page.contactId))
        original = c
        firstName.text = c.first_name || ""
        lastName.text = c.last_name || ""
        company.text = c.company || ""
        birthday.text = c.birthday_input || ""
        notes.text = c.notes || ""
        for (const p of c.phones || []) phones.append({ kind: p.kind, value: p.number })
        for (const e of c.emails || []) emails.append({ kind: e.kind, value: e.address })
    }
    Component.onCompleted: load()

    function entries(model, field) {
        const out = []
        for (let i = 0; i < model.count; i++) {
            const row = model.get(i)
            const entry = { kind: row.kind }
            entry[field] = row.value
            out.push(entry)
        }
        return out
    }

    function buildDraft() {
        return {
            id: page.contactId,
            first_name: firstName.text,
            last_name: lastName.text,
            company: company.text,
            phones: entries(phones, "number"),
            emails: entries(emails, "address"),
            birthday: birthday.text,
            notes: notes.text,
            photo: original.photo || "",
            favorite: !!original.favorite
        }
    }

    function openSaved(id) {
        page.stack.replace(Qt.resolvedUrl("ContactPage.qml"), { people: page.people, contactId: id })
    }

    // Erro (nome vazio, data inválida): o People avisa com `failed` e a
    // página continua aberta.
    function save() {
        const id = page.people.saveContact(JSON.stringify(buildDraft()))
        if (!id) return
        Qt.inputMethod.hide()
        page.isNew ? openSaved(id) : page.stack.pop()
    }

    function cancel() {
        Qt.inputMethod.hide()
        page.stack.pop()
    }

    Rectangle { anchors.fill: parent; color: Theme.background }

    Label {
        id: title
        x: Theme.pageMargin
        y: Theme.margin
        text: page.isNew ? "novo contato" : "editar contato"
        textStyle: "title"
    }

    // Botão redondo "+" com o rótulo: "+ telefone", "+ email".
    component AddRow: Tilt {
        id: add
        property string text
        width: parent ? parent.width : 0
        height: 52
        Rectangle {
            id: ring
            anchors.verticalCenter: parent.verticalCenter
            width: 34; height: 34; radius: 17
            color: add.pressed ? Theme.foreground : "transparent"
            border.color: Theme.foreground
            border.width: 2
            Icon { anchors.centerIn: parent; name: "add"; size: 18; color: add.pressed ? Theme.background : Theme.foreground }
        }
        Text {
            anchors.left: ring.right
            anchors.leftMargin: 14
            anchors.verticalCenter: parent.verticalCenter
            text: add.text
            color: Theme.foreground
            font.family: Theme.fontFamily
            font.pixelSize: Theme.fontMediumLarge
        }
    }

    // Um telefone ou email: o tipo (seletor), o campo e o botão de tirar.
    component Entry: Column {
        id: entry
        required property int index
        required property string kind
        required property string value
        property var listModel
        property var kinds: []
        property string placeholder
        property int hints: Qt.ImhNone

        width: parent ? parent.width : 0
        spacing: 4

        KindPicker {
            width: parent.width * 0.6
            options: entry.kinds
            value: entry.kind
            onPicked: (v) => entry.listModel.setProperty(entry.index, "kind", v)
        }
        Item {
            width: parent.width
            height: field.height
            TextBox {
                id: field
                anchors.left: parent.left
                anchors.right: removeButton.left
                anchors.rightMargin: Theme.margin
                placeholder: entry.placeholder
                inputMethodHints: entry.hints
                Component.onCompleted: text = entry.value
                onTextChanged: entry.listModel.setProperty(entry.index, "value", text)
            }
            Tilt {
                id: removeButton
                anchors.right: parent.right
                anchors.verticalCenter: field.verticalCenter
                width: Theme.touchTarget
                height: Theme.touchTarget
                onClicked: entry.listModel.remove(entry.index)
                Icon { anchors.centerIn: parent; name: "dismiss"; size: 20 }
            }
        }
    }

    Flickable {
        id: flick
        anchors { top: title.bottom; topMargin: Theme.margin; left: parent.left; right: parent.right; bottom: parent.bottom; bottomMargin: 64.8 }
        contentHeight: form.height + Theme.pageMargin * 2
        clip: true

        Column {
            id: form
            x: Theme.pageMargin
            width: parent.width - Theme.pageMargin * 2
            spacing: Theme.margin

            Avatar {
                width: 100
                height: 100
                source: page.original.photo || ""
            }

            TextBox { id: firstName; width: parent.width; header: "Nome" }
            TextBox { id: lastName; width: parent.width; header: "Sobrenome" }
            TextBox { id: company; width: parent.width; header: "Empresa" }

            Label { text: "Telefone"; textStyle: "subtle"; visible: phones.count > 0 }
            Repeater {
                model: phones
                delegate: Entry {
                    listModel: phones
                    kinds: page.phoneKinds
                    placeholder: "número"
                    hints: Qt.ImhDialableCharactersOnly
                }
            }
            AddRow { text: "telefone"; onClicked: phones.append({ kind: "celular", value: "" }) }

            Label { text: "Email"; textStyle: "subtle"; visible: emails.count > 0 }
            Repeater {
                model: emails
                delegate: Entry {
                    listModel: emails
                    kinds: page.emailKinds
                    placeholder: "endereço de email"
                    hints: Qt.ImhEmailCharactersOnly
                }
            }
            AddRow { text: "email"; onClicked: emails.append({ kind: "pessoal", value: "" }) }

            TextBox {
                id: birthday
                width: parent.width
                header: "Aniversário"
                placeholder: "dd/mm/aaaa"
                inputMethodHints: Qt.ImhPreferNumbers
            }
            TextBox { id: notes; width: parent.width; header: "Observações" }
        }
    }

    AppBar {
        buttons: [
            AppBarButton { icon: "checkmark"; text: "salvar"; onClicked: page.save() },
            AppBarButton { icon: "dismiss"; text: "cancelar"; onClicked: page.cancel() }
        ]
    }
}
