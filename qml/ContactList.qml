import QtQuick
import Mosaic.Controls

// Lista alfabética com os quadrados de letra do telefone; tocar numa letra
// abre a grade de saltos em tela cheia. `rows` já vem em ordem e com a letra
// de cada um: [{id, name, letter, photo, favorite}].
// (Mesmo comportamento da LetterList do Música e da lista de apps do shell.)
Item {
    id: root

    property var rows: []
    property bool selecting: false
    // id → true para os marcados.
    property var selected: ({})
    signal picked(string contactId)

    readonly property real rowHeight: 66

    function showJump() { jump.show() }
    function hideJump() { jump.hide() }

    ListModel { id: model }
    function rebuild() {
        model.clear()
        for (const r of root.rows)
            model.append({ contactId: r.id, name: r.name, letter: r.letter, photo: r.photo || "" })
    }
    onRowsChanged: rebuild()
    Component.onCompleted: rebuild()

    ListView {
        id: list
        anchors.fill: parent
        clip: true
        model: model
        section.property: "letter"
        section.delegate: Tilt {
            id: sec
            required property string section
            width: ListView.view.width
            height: root.rowHeight
            onClicked: jump.show()
            Rectangle {
                anchors.verticalCenter: parent.verticalCenter
                width: 54
                height: 54
                color: "transparent"
                border.color: Theme.accent
                border.width: 2
                Text {
                    anchors { left: parent.left; bottom: parent.bottom; margins: 5 }
                    text: sec.section
                    color: Theme.accent
                    font.family: Theme.fontFamily
                    font.pixelSize: Theme.fontLarge
                    font.weight: Font.Light
                }
            }
        }
        delegate: ContactRow {
            required property string contactId
            required name
            required photo
            width: ListView.view.width
            height: root.rowHeight
            selecting: root.selecting
            checked: !!root.selected[contactId]
            onClicked: root.picked(contactId)
        }
        footer: Item { width: 1; height: Theme.margin * 2 }
    }

    // Grade de saltos: todas as letras, as que têm contatos na cor de destaque.
    Rectangle {
        id: jump
        property bool open: false
        property Item previousFocus: null

        function show() {
            previousFocus = root.Window.activeFocusItem
            open = true
            forceActiveFocus()
        }
        function hide() {
            open = false
            if (previousFocus) previousFocus.forceActiveFocus()
            previousFocus = null
        }

        parent: root.Window.contentItem
        anchors.fill: parent
        z: 100
        // The jump list covers the page in the theme background.
        color: Theme.light ? "#e6ffffff" : "#e6000000"
        visible: opacity > 0
        opacity: open ? 1 : 0
        Behavior on opacity { NumberAnimation { duration: Theme.durationFast } }
        MouseArea { anchors.fill: parent; onClicked: jump.hide() }
        Keys.onBackPressed: (e) => { jump.hide(); e.accepted = true }
        Keys.onEscapePressed: (e) => { jump.hide(); e.accepted = true }

        readonly property var present: {
            const s = {}
            for (const r of root.rows) s[r.letter] = true
            return s
        }

        function jumpTo(letter) {
            for (let i = 0; i < model.count; i++) {
                if (model.get(i).letter !== letter) continue
                list.positionViewAtIndex(i, ListView.Beginning)
                // Deixa à vista o quadrado da letra, acima do primeiro contato.
                list.contentY -= root.rowHeight
                break
            }
            hide()
        }

        Grid {
            anchors.centerIn: parent
            columns: 4
            spacing: 8
            Repeater {
                model: "#abcdefghijklmnopqrstuvwxyz".split("")
                delegate: Tilt {
                    id: cell
                    required property string modelData
                    readonly property bool has: !!jump.present[modelData]
                    width: 86
                    height: 86
                    tiltEnabled: has
                    onClicked: if (has) jump.jumpTo(modelData)
                    Rectangle {
                        anchors.fill: parent
                        color: cell.has ? Theme.accent : Theme.chrome
                    }
                    Text {
                        anchors { left: parent.left; bottom: parent.bottom; margins: 8 }
                        text: cell.modelData
                        color: cell.has ? "#ffffff" : (Theme.light ? Theme.disabled : "#555555")
                        font.family: Theme.fontFamily
                        font.pixelSize: Theme.fontLarge
                        font.weight: Font.Light
                    }
                }
            }
        }
    }
}
