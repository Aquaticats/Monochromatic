import QtQuick
import QtQuick.Window
import org.kde.plasma.core as PlasmaCore
import org.kde.plasma.plasmoid

Window {
    id: fixtureWindow
    visible: true
    width: 1
    height: 1

    readonly property int panelHeight: 48
    readonly property int targetRows: 2
    readonly property int trayIconCount: 8
    readonly property int iconCellWidth: 26
    readonly property int expectedCellHeight: Math.floor(panelHeight / targetRows)
    readonly property int expectedImplicitWidth: iconCellWidth * Math.ceil(trayIconCount / targetRows)
    readonly property string mode: {
        const args = Qt.application.arguments
        const separator = args.indexOf("--")
        return (separator >= 0 && separator + 1 < args.length) ? args[separator + 1] : "helper"
    }

    function fail(message) {
        console.log("FAIL " + message)
        Qt.exit(1)
    }

    Item {
        id: panel

        Item {
            id: trayChild
            visible: false
            property var applet: trayItem
        }
    }

    QtObject {
        id: trayItem
        property var plasmoid: trayApplet
        property bool vertical: false
        property real height: fixtureWindow.panelHeight
        property real width: 400
        property var visibleLayout: tasksGrid
    }

    QtObject {
        id: trayApplet
        property string pluginName: "org.kde.plasma.systemtray"
        property int constraintHints: 0
    }

    QtObject {
        id: tasksGrid
        property int count: fixtureWindow.trayIconCount
        property bool autoSize: false
        property real gridThickness: fixtureWindow.panelHeight
        property real itemSize: 22
        property real cellSpacing: 4
        property real smallSizeCellLength: 26
        property real cellWidth: fixtureWindow.iconCellWidth
        property int rowsOrColumns: 1
        property real cellHeight: fixtureWindow.panelHeight
        property real implicitWidth: 0
    }

    Timer {
        id: exitTimer
        interval: 20
        repeat: false
        running: false
        onTriggered: Qt.exit(0)
    }

    Timer {
        id: stillTimer
        interval: 500
        repeat: false
        running: false
        onTriggered: {
            if (helper.retryCount !== 0) {
                fixtureWindow.fail("retry timer ran " + helper.retryCount + " times")
                return
            }
            if (tasksGrid.cellHeight !== fixtureWindow.expectedCellHeight) {
                fixtureWindow.fail("cellHeight changed to " + tasksGrid.cellHeight)
                return
            }
            if (tasksGrid.implicitWidth !== fixtureWindow.expectedImplicitWidth) {
                fixtureWindow.fail("implicitWidth changed to " + tasksGrid.implicitWidth)
                return
            }
            console.log("STANDING_STILL retryCount=0")
            exitTimer.start()
        }
    }

    property var helper: null

    Component.onCompleted: {
        if (mode === "control") {
            console.log("PANEL_READY")
            exitTimer.start()
            return
        }
        const component = Qt.createComponent(Qt.resolvedUrl("../../plasmoid/contents/ui/main.qml"))
        if (component.status !== Component.Ready) {
            fixtureWindow.fail("main.qml did not load: " + component.errorString())
            return
        }
        helper = component.createObject(panel)
        if (!helper) {
            fixtureWindow.fail("main.qml created no object")
            return
        }
        if (!helper.overridesApplied) {
            fixtureWindow.fail("overrides were not applied")
            return
        }
        if (helper.attachedSystrayItem !== trayItem) {
            fixtureWindow.fail("attached to the wrong System Tray item")
            return
        }
        if (helper.attachedSystrayApplet !== trayApplet) {
            fixtureWindow.fail("attached to the wrong System Tray applet")
            return
        }
        if (helper.attachedTasksGrid !== tasksGrid) {
            fixtureWindow.fail("attached to the wrong tasks grid")
            return
        }
        if (tasksGrid.cellHeight !== fixtureWindow.expectedCellHeight) {
            fixtureWindow.fail("cellHeight is " + tasksGrid.cellHeight + ", not " + fixtureWindow.expectedCellHeight)
            return
        }
        if (tasksGrid.implicitWidth !== fixtureWindow.expectedImplicitWidth) {
            fixtureWindow.fail("implicitWidth is " + tasksGrid.implicitWidth + ", not " + fixtureWindow.expectedImplicitWidth)
            return
        }
        const expectedHints = 0 | Plasmoid.CanFillArea
        if (trayApplet.constraintHints !== expectedHints) {
            fixtureWindow.fail("constraintHints is " + trayApplet.constraintHints + ", not " + expectedHints)
            return
        }
        if (Plasmoid.status !== PlasmaCore.Types.HiddenStatus) {
            fixtureWindow.fail("Plasmoid.status is " + Plasmoid.status + ", not " + PlasmaCore.Types.HiddenStatus)
            return
        }
        if (mode === "still") {
            stillTimer.start()
            return
        }
        console.log("TWO_ROWS cellHeight=" + tasksGrid.cellHeight + " implicitWidth=" + tasksGrid.implicitWidth)
        exitTimer.start()
    }
}
