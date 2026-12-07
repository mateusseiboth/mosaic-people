import QtQuick
import Mosaic.Controls

// PESSOAS / configurações: ordem da lista, como mostrar os nomes e
// importar ou exportar um arquivo vCard.
Page {
    id: page

    property var people
    property var app            // Main: sortBy, nameOrder, setPrefs()

    function importedText(n) {
        return ({ 0: "Nenhum contato novo no arquivo.", 1: "1 contato importado." })[n] || n + " contatos importados."
    }
    function exportedText(n) {
        return ({ 0: "Nenhum contato para exportar.", 1: "1 contato exportado." })[n] || n + " contatos exportados."
    }

    Rectangle { anchors.fill: parent; color: Theme.background }

    Label { id: title; x: Theme.pageMargin; y: Theme.margin; text: "Pessoas"; textStyle: "title" }
    Label {
        id: header
        x: Theme.pageMargin - 2
        anchors.top: title.bottom
        anchors.topMargin: -4
        text: "configurações"
        textStyle: "huge"
    }

    Flickable {
        anchors { top: header.bottom; topMargin: Theme.margin; left: parent.left; right: parent.right; bottom: parent.bottom }
        contentHeight: col.height + Theme.pageMargin
        clip: true

        Column {
            id: col
            x: Theme.pageMargin
            width: parent.width - Theme.pageMargin * 2
            spacing: Theme.margin * 1.4

            Label { text: "Ordenar lista por"; textStyle: "subtle" }
            QtObject {
                id: sortGroup
                property int value: page.app.sortBy === "last" ? 1 : 0
                onValueChanged: page.app.setPrefs(value === 1 ? "last" : "first", page.app.nameOrder)
            }
            RadioButton { text: "nome"; group: sortGroup; value: 0 }
            RadioButton { text: "sobrenome"; group: sortGroup; value: 1 }

            Label { text: "Exibir nomes como"; textStyle: "subtle" }
            QtObject {
                id: orderGroup
                property int value: page.app.nameOrder === "last_first" ? 1 : 0
                onValueChanged: page.app.setPrefs(page.app.sortBy, value === 1 ? "last_first" : "first_last")
            }
            RadioButton { text: "nome sobrenome"; group: orderGroup; value: 0 }
            RadioButton { text: "sobrenome, nome"; group: orderGroup; value: 1 }

            Item { width: 1; height: Theme.margin }

            Label { text: "Importar e exportar"; textStyle: "subtle" }
            TextBox {
                id: path
                width: parent.width
                header: "Arquivo vCard"
                Component.onCompleted: text = page.people.defaultVcardPath()
            }
            Row {
                spacing: Theme.margin
                Button { text: "importar"; enabled: path.text.trim().length > 0; onClicked: page.people.importVcard(path.text) }
                Button { text: "exportar"; enabled: path.text.trim().length > 0; onClicked: page.people.exportVcard(path.text) }
            }
        }
    }

    MessageBox {
        id: done
        buttons: ["ok"]
    }
    Connections {
        target: page.people
        function onImported(count) { done.message = page.importedText(count); done.show() }
        function onExported(count) { done.message = page.exportedText(count); done.show() }
    }
}
