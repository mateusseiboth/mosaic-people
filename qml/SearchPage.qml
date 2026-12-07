import QtQuick
import Mosaic.Controls

// Localizar: a caixa no topo e os contatos que casam, sem diferenciar
// acentos; números também valem.
Page {
    id: page

    property var people
    property string query: ""

    readonly property var results: {
        if (!people || query.trim().length === 0) return []
        people.contactsJson
        return JSON.parse(people.find(query))
    }

    Rectangle { anchors.fill: parent; color: Theme.background }

    Label { id: title; x: Theme.pageMargin; y: Theme.margin; text: "Pessoas"; textStyle: "title" }

    TextBox {
        id: box
        anchors { top: title.bottom; topMargin: Theme.margin; left: parent.left; right: parent.right; leftMargin: Theme.pageMargin; rightMargin: Theme.pageMargin }
        placeholder: "localizar"
        onTextChanged: page.query = text
        Component.onCompleted: forceActiveFocus()
    }

    Label {
        visible: page.query.trim().length > 0 && page.results.length === 0
        anchors { top: box.bottom; topMargin: Theme.margin; left: box.left; right: box.right }
        text: "Nenhum resultado."
        textStyle: "subtle"
    }

    ListView {
        anchors { top: box.bottom; topMargin: Theme.margin; left: box.left; right: box.right; bottom: parent.bottom }
        clip: true
        model: page.results
        delegate: ContactRow {
            required property var modelData
            width: ListView.view.width
            name: modelData.name
            photo: modelData.photo || ""
            onClicked: {
                Qt.inputMethod.hide()
                page.stack.push(Qt.resolvedUrl("ContactPage.qml"), { people: page.people, contactId: modelData.id })
            }
        }
    }
}
