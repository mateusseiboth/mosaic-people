import QtQuick
import QtQuick.Window
import QtCore
import Mosaic.Controls
import Mosaic.People

Window {
    id: win
    width: 432
    height: 960
    visible: true
    visibility: Qt.platform.pluginName === "eglfs" ? Window.FullScreen : Window.Windowed
    color: Theme.background
    title: "Pessoas"

    People { id: people }

    // Preferências da lista em ~/.config/mosaic/people.ini. No modo demo
    // valem só enquanto o app está aberto.
    Settings {
        id: prefs
        location: StandardPaths.writableLocation(StandardPaths.ConfigLocation) + "/mosaic/people.ini"
        category: "people"
        property string sortBy: "first"          // "first" | "last"
        property string nameOrder: "first_last"  // "first_last" | "last_first"
    }
    property string sortBy: prefs.sortBy
    property string nameOrder: prefs.nameOrder
    onSortByChanged: people.setOrder(sortBy, nameOrder)
    onNameOrderChanged: people.setOrder(sortBy, nameOrder)
    Component.onCompleted: people.setOrder(sortBy, nameOrder)

    function setPrefs(newSortBy, newNameOrder) {
        win.sortBy = newSortBy
        win.nameOrder = newNameOrder
        if (people.demo) return
        prefs.sortBy = newSortBy
        prefs.nameOrder = newNameOrder
        prefs.sync()
    }

    PageStack {
        id: stack
        anchors.fill: parent
        anchors.topMargin: Qt.platform.pluginName === "wayland" ? 0 : 26
        Component.onCompleted: {
            push(Qt.resolvedUrl("PeoplePage.qml"), { people: people, app: win })
            // `mosaic-people --contact <id>`: a contact pinned to Start opens its card.
            const args = Qt.application.arguments
            const i = args.indexOf("--contact")
            if (i >= 0 && i + 1 < args.length)
                push(Qt.resolvedUrl("ContactPage.qml"), { people: people, contactId: args[i + 1] })
        }
    }

    // Algo que o usuário pediu não deu certo (abrir o Telefone, salvar…).
    MessageBox {
        id: failure
        z: 200
        buttons: ["ok"]
    }
    Connections {
        target: people
        function onFailed(message) { failure.message = message; failure.show() }
    }

    // Development: `--screenshots=<dir>` walks through the main screens.
    Timer {
        readonly property string dir: {
            const a = Qt.application.arguments.find(s => s.startsWith("--screenshots="))
            return a ? a.split("=")[1] : ""
        }
        property int step: 0
        interval: 1300
        repeat: true
        running: dir.length > 0
        onTriggered: {
            const save = n => win.contentItem.grabToImage(r => r.saveToFile(dir + "/" + n + ".png"))
            const page = () => stack.get(0)
            const steps = [
                () => save("contacts"),
                () => page().contactList.showJump(),
                () => save("jump"),
                () => { page().contactList.hideJump(); page().pivot.goTo(1) },
                () => save("recent"),
                () => page().pivot.goTo(2),
                () => save("favorites"),
                () => { page().pivot.goTo(0); page().openContact("demo-agata") },
                () => save("contact"),
                () => stack.currentItem.edit(),
                () => save("edit"),
                () => { stack.pop(); stack.pop(); page().addContact() },
                () => save("new"),
                () => { stack.pop(); page().startSelecting(); page().toggle("demo-ana"); page().toggle("demo-bruno") },
                () => save("select"),
                () => { page().stopSelecting(); page().openSettings() },
                () => save("settings"),
            ]
            if (step < steps.length) steps[step]()
            else Qt.quit()
            step++
        }
    }
}
