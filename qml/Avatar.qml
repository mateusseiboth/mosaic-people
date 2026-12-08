import QtQuick
import Mosaic.Controls

// A foto do contato, quadrada; sem foto, um quadrado na cor de destaque com
// o ícone de pessoa.
Item {
    id: avatar

    // Caminho da imagem ("" = sem foto).
    property string source
    property real iconSize: width * 0.5

    readonly property string url: source.length === 0 ? "" : (source.startsWith("/") ? "file://" + source : source)

    Rectangle {
        anchors.fill: parent
        visible: img.status !== Image.Ready
        color: Theme.accent
        Icon {
            anchors.centerIn: parent
            name: "person"
            size: avatar.iconSize
            color: "#ffffff"
        }
    }
    Image {
        id: img
        anchors.fill: parent
        source: avatar.url
        sourceSize: Qt.size(Math.round(avatar.width * 2), Math.round(avatar.height * 2))
        fillMode: Image.PreserveAspectCrop
        asynchronous: true
        visible: status === Image.Ready
    }
}
