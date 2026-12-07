import QtQuick
import Mosaic.Controls

// Seletor de tipo no estilo do ListPicker do telefone: fechado mostra o
// valor numa caixa com borda; tocar abre a lista ali mesmo, com o valor
// atual na cor de destaque; tocar numa opção escolhe e fecha.
Item {
    id: picker

    property var options: []
    property string value
    property bool expanded: false
    signal picked(string value)

    readonly property real rowHeight: 43.2

    implicitHeight: frame.height
    height: implicitHeight

    function choose(option) {
        picker.value = option
        picker.expanded = false
        picker.picked(option)
    }

    Rectangle {
        id: frame
        width: parent.width
        height: picker.expanded ? picker.options.length * picker.rowHeight + 8 : picker.rowHeight
        color: picker.expanded ? Theme.background : "transparent"
        border.color: picker.expanded ? Theme.accent : Theme.border
        border.width: 2.7
        clip: true
        Behavior on height { NumberAnimation { duration: Theme.durationFast; easing.type: Easing.OutCubic } }

        // Fechado: o valor atual.
        Tilt {
            anchors.fill: parent
            visible: !picker.expanded
            onClicked: picker.expanded = true
            Text {
                anchors.left: parent.left
                anchors.leftMargin: 10
                anchors.verticalCenter: parent.verticalCenter
                text: picker.value
                color: Theme.foreground
                font.family: Theme.fontFamily
                font.pixelSize: Theme.fontMedium
            }
        }

        // Aberto: todas as opções.
        Column {
            y: 4
            width: parent.width
            visible: picker.expanded
            Repeater {
                model: picker.options
                delegate: Tilt {
                    id: option
                    required property string modelData
                    width: parent.width
                    height: picker.rowHeight
                    onClicked: picker.choose(modelData)
                    Text {
                        anchors.left: parent.left
                        anchors.leftMargin: 10
                        anchors.verticalCenter: parent.verticalCenter
                        text: option.modelData
                        color: option.modelData === picker.value ? Theme.accent : Theme.foreground
                        font.family: Theme.fontFamily
                        font.pixelSize: Theme.fontMedium
                    }
                }
            }
        }
    }
}
