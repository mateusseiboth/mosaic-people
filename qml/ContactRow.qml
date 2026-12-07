import QtQuick
import Mosaic.Controls

// Uma pessoa numa lista: a foto (ou o quadrado de destaque) e o nome. No
// modo de seleção aparece a caixa de seleção à esquerda.
Tilt {
    id: row

    property string name
    property string photo
    property bool selecting: false
    property bool checked: false

    height: 66

    // Mesmo desenho da CheckBox dos controles; o toque é da linha inteira.
    Rectangle {
        id: box
        visible: row.selecting
        width: row.selecting ? 29 : 0
        height: 29
        anchors.verticalCenter: parent.verticalCenter
        color: row.pressed ? Theme.accent : "transparent"
        border.color: Theme.foreground
        border.width: 2.7
        Icon {
            anchors.centerIn: parent
            name: "checkmark"
            size: 22
            visible: row.checked
        }
    }

    Avatar {
        id: avatar
        anchors.left: box.right
        anchors.leftMargin: row.selecting ? 14 : 0
        anchors.verticalCenter: parent.verticalCenter
        width: 54
        height: 54
        source: row.photo
    }

    Text {
        anchors.left: avatar.right
        anchors.leftMargin: 14
        anchors.right: parent.right
        anchors.verticalCenter: parent.verticalCenter
        text: row.name
        elide: Text.ElideRight
        color: Theme.foreground
        font.family: Theme.fontFamily
        font.pixelSize: Theme.fontMediumLarge
    }
}
