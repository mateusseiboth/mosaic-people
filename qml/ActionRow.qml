import QtQuick
import Mosaic.Controls

// Uma linha do cartão do contato: a ação em letra grande ("ligar para
// celular") e o detalhe em cinza (o número). `interactive: false` para as
// linhas que só informam (aniversário, observações).
Tilt {
    id: action

    property string title
    property string subtitle
    property bool interactive: true
    property bool wrap: false

    height: column.height + 14
    tiltEnabled: interactive

    Column {
        id: column
        width: parent.width
        anchors.verticalCenter: parent.verticalCenter
        spacing: -2
        Text {
            width: parent.width
            text: action.title
            elide: Text.ElideRight
            color: Theme.foreground
            font.family: Theme.fontFamily
            font.pixelSize: Theme.fontMediumLarge
        }
        Text {
            width: parent.width
            visible: action.subtitle.length > 0
            text: action.subtitle
            wrapMode: action.wrap ? Text.Wrap : Text.NoWrap
            elide: action.wrap ? Text.ElideNone : Text.ElideRight
            color: Theme.subtle
            font.family: Theme.fontFamily
            font.pixelSize: Theme.fontSmall
        }
    }
}
