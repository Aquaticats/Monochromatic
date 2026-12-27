// A small Qt Quick Controls fixture built from the minimal QML shape of
// package-deprecated/file-manager/variant-qt/qml/main.qml: an ApplicationWindow with a title,
// a status label, and two buttons whose text Qt exposes as accessible names.
// No button takes startup focus, so Orca first announces the window title;
// Tab then moves Qt's focus between the buttons.
// Startup focus can make Orca 51.2 skip the title:
// doc/troubleshooting/qt-quick-startup-focus-skips-orca-window-title.md
import QtQuick 2.15
import QtQuick.Controls 2.15
import QtQuick.Window 2.15

ApplicationWindow {
    width: 400
    height: 300
    visible: true
    title: "Qt Browser Picker"

    Column {
        anchors.centerIn: parent
        spacing: 16

        Label {
            text: "Choose a browser"
        }

        Button {
            text: "Firefox"
        }

        Button {
            text: "Chromium"
        }
    }
}
