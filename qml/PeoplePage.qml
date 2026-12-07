import QtQuick
import Mosaic.Controls

// PESSOAS: pivot contatos | recentes | favoritos e a barra com adicionar,
// localizar e selecionar. Selecionando: caixas de seleção e "excluir".
Page {
    id: page

    property var people
    property var app            // Main: preferências da lista
    property alias pivot: pivot
    property alias contactList: contactList

    readonly property var contacts: people ? JSON.parse(people.contactsJson) : []
    readonly property var recent: people ? JSON.parse(people.recentJson) : []
    readonly property var favorites: people ? JSON.parse(people.favoritesJson) : []

    property bool selecting: false
    // id → true para os marcados.
    property var selected: ({})
    readonly property int selectedCount: Object.keys(selected).length

    function openContact(id) {
        page.stack.push(Qt.resolvedUrl("ContactPage.qml"), { people: page.people, contactId: id })
    }
    function addContact() {
        page.stack.push(Qt.resolvedUrl("EditPage.qml"), { people: page.people, contactId: "" })
    }
    function openSearch() {
        page.stack.push(Qt.resolvedUrl("SearchPage.qml"), { people: page.people })
    }
    function openSettings() {
        page.stack.push(Qt.resolvedUrl("SettingsPage.qml"), { people: page.people, app: page.app })
    }

    function startSelecting() {
        selected = {}
        selecting = true
        pivot.goTo(0)
        backTrap.forceActiveFocus()
    }
    function stopSelecting() {
        selecting = false
        selected = {}
        page.stack.forceActiveFocus()
    }
    function toggle(id) {
        const s = Object.assign({}, selected)
        const wasChecked = !!s[id]
        delete s[id]
        if (!wasChecked) s[id] = true
        selected = s
    }
    function pick(id) {
        if (selecting) return toggle(id)
        openContact(id)
    }
    function deleteSelected() {
        people.deleteContacts(JSON.stringify(Object.keys(selected)))
        stopSelecting()
    }

    Rectangle { anchors.fill: parent; color: Theme.background }

    // Com a seleção aberta, Voltar só sai da seleção.
    Item {
        id: backTrap
        Keys.onBackPressed: (e) => { page.stopSelecting(); e.accepted = true }
        Keys.onEscapePressed: (e) => { page.stopSelecting(); e.accepted = true }
    }

    Pivot {
        id: pivot
        anchors { left: parent.left; right: parent.right; top: parent.top; bottom: parent.bottom; bottomMargin: 64.8 }
        title: "Pessoas"

        PivotItem {
            header: "contatos"
            ContactList {
                id: contactList
                anchors.fill: parent
                anchors.leftMargin: Theme.pageMargin
                anchors.rightMargin: Theme.pageMargin
                rows: page.contacts
                selecting: page.selecting
                selected: page.selected
                onPicked: (id) => page.pick(id)
            }
            Label {
                visible: page.contacts.length === 0
                x: Theme.pageMargin
                width: parent.width - Theme.pageMargin * 2
                text: page.people && page.people.broken
                      ? "Não foi possível ler os contatos salvos."
                      : "Nenhum contato. Toque em adicionar para criar um."
                textStyle: "subtle"
            }
        }

        PivotItem {
            header: "recentes"
            ListView {
                anchors.fill: parent
                anchors.leftMargin: Theme.pageMargin
                anchors.rightMargin: Theme.pageMargin
                clip: true
                model: page.recent
                delegate: ContactRow {
                    required property var modelData
                    width: ListView.view.width
                    name: modelData.name
                    photo: modelData.photo || ""
                    onClicked: page.openContact(modelData.id)
                }
            }
            Label {
                visible: page.recent.length === 0
                x: Theme.pageMargin
                width: parent.width - Theme.pageMargin * 2
                text: "Os contatos que você abrir aparecem aqui."
                textStyle: "subtle"
            }
        }

        PivotItem {
            header: "favoritos"
            ListView {
                anchors.fill: parent
                anchors.leftMargin: Theme.pageMargin
                anchors.rightMargin: Theme.pageMargin
                clip: true
                model: page.favorites
                delegate: ContactRow {
                    required property var modelData
                    width: ListView.view.width
                    name: modelData.name
                    photo: modelData.photo || ""
                    onClicked: page.openContact(modelData.id)
                }
            }
            Label {
                visible: page.favorites.length === 0
                x: Theme.pageMargin
                width: parent.width - Theme.pageMargin * 2
                text: "Nenhum favorito. Abra um contato e toque em fixar."
                textStyle: "subtle"
            }
        }
    }

    AppBar {
        visible: !page.selecting
        buttons: [
            AppBarButton { icon: "add"; text: "adicionar"; onClicked: page.addContact() },
            AppBarButton { icon: "search"; text: "localizar"; enabled: page.contacts.length > 0; onClicked: page.openSearch() },
            AppBarButton { icon: "multiselect"; text: "selecionar"; enabled: page.contacts.length > 0; onClicked: page.startSelecting() }
        ]
        menuItems: [
            AppBarMenuItem { text: "configurações"; onTriggered: page.openSettings() }
        ]
    }

    AppBar {
        visible: page.selecting
        buttons: [
            AppBarButton { icon: "delete"; text: "excluir"; enabled: page.selectedCount > 0; onClicked: confirm.show() }
        ]
    }

    MessageBox {
        id: confirm
        title: page.selectedCount === 1 ? "Excluir contato?" : "Excluir contatos?"
        message: page.selectedCount === 1
                 ? "O contato selecionado será excluído deste telefone."
                 : page.selectedCount + " contatos serão excluídos deste telefone."
        buttons: ["excluir", "cancelar"]
        onClosed: (i) => { if (i === 0) page.deleteSelected() }
    }
}
