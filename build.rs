use cxx_qt_build::{CxxQtBuilder, QmlFile, QmlModule};

fn main() {
    let files = [
        "qml/Main.qml",
        "qml/PeoplePage.qml",
        "qml/ContactList.qml",
        "qml/ContactRow.qml",
        "qml/Avatar.qml",
        "qml/ContactPage.qml",
        "qml/ActionRow.qml",
        "qml/EditPage.qml",
        "qml/KindPicker.qml",
        "qml/SearchPage.qml",
        "qml/SettingsPage.qml",
    ]
    .map(QmlFile::from);
    CxxQtBuilder::new_qml_module(QmlModule::new("Mosaic.People").qml_files(files))
        .qt_module("Quick")
        .include_dir("include")
        .file("src/bridge.rs")
        .build();
}
