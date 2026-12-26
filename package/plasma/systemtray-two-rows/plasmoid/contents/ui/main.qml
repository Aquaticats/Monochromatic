/*
    SPDX-License-Identifier: LGPL-3.0-or-later
*/

// What:     `import QtQuick` loads Qt's core UI runtime (visual items, timers,
//           `Connections`, and `Qt.binding`). Unlike TS, QML imports whole
//           modules by namespace rather than individual symbols.
// Why:      Gives this widget `Timer`, `Connections`, `Component`, and `Qt`.
//
// In TS you'd write (pseudocode):
// ```ts
// import * as QtQuick from "qt-quick";
// ```
import QtQuick

// What:     `import org.kde.kirigami as Kirigami` loads KDE's UI primitives
//           under the namespace `Kirigami` (used for `Kirigami.Icon` and
//           `Kirigami.Units.iconSizes.small`).
// Why:      Provides a standard small icon handle visible only in Panel Edit Mode.
//
// In TS you'd write (pseudocode):
// ```ts
// import * as Kirigami from "org.kde.kirigami";
// ```
import org.kde.kirigami as Kirigami

// What:     `import org.kde.plasma.core as PlasmaCore` loads Plasma's shared
//           enums, including `PlasmaCore.Types.HiddenStatus`.
// Why:      Lets us mark this widget hidden so the panel gives it zero width
//           and zero column spacing outside Panel Edit Mode.
//
// In TS you'd write (pseudocode):
// ```ts
// import * as PlasmaCore from "org.kde.plasma.core";
// ```
import org.kde.plasma.core as PlasmaCore

// What:     `import org.kde.plasma.plasmoid` brings `PlasmoidItem` and the
//           attached `Plasmoid` object (and its `CanFillArea` flag) into scope.
// Why:      Every Plasma 6 widget must use `PlasmoidItem` as its root element.
//
// In TS you'd write (pseudocode):
// ```ts
// import { PlasmoidItem, Plasmoid } from "org.kde.plasma.plasmoid";
// ```
import org.kde.plasma.plasmoid

// What:     `PlasmoidItem { ... }` declares the root component of this widget.
//           In QML, a type name followed by `{ ... }` instantiates an object
//           whose properties, child objects, and methods live inside the braces.
// Why:      Plasma loads this root item directly into the panel's `AppletContainer`.
//
// In TS you'd write (pseudocode):
// ```ts
// const root = new PlasmoidItem();
// ```
PlasmoidItem {
    // What:     `id: root` names this QML instance so inner components and
    //           callbacks can refer to it unambiguously.
    // Why:      Allows child timers, connections, and closures to read/write
    //           fields on this root item.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const root = this;
    // ```
    id: root

    // What:     `readonly property int targetRowCount: 2` declares an immutable
    //           32-bit integer property (`int`, vs `real` for floating point or
    //           `var` for untyped JS values) on `root`.
    // Why:      Row counts are whole numbers; `int` avoids float conversions.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // readonly targetRowCount: number = 2;
    // ```
    readonly property int targetRowCount: 2

    // Immutable integer bounding how many parent hops we walk to find the panel layout.
    readonly property int maxParentHops: 8

    // Immutable integer bounding startup retries if System Tray loads after this widget.
    readonly property int maxRetryAttempts: 25

    // What:     `property var ...` declares a mutable untyped JS-value field
    //           on `root` (vs typed `int`/`bool`/`Item` which reject `null` or
    //           non-Item QObjects).
    // Why:      Holds references to the panel layout, sibling System Tray
    //           objects, and saved constraint flags across lifecycle hooks,
    //           starting at `null` until discovered.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let panelLayout: PanelGridLayout | null = null;
    // ```
    property var panelLayout: null

    // Sibling `org.kde.plasma.systemtray` ContainmentItem once discovered.
    property var attachedSystrayItem: null

    // Sibling System Tray's `Plasma::Applet` object whose `constraintHints` we update.
    property var attachedSystrayApplet: null

    // Sibling System Tray's `tasksGrid` (`GridView`, exported as `visibleLayout`).
    property var attachedTasksGrid: null

    // Saved `constraintHints` bitmask before we OR in `CanFillArea`, for clean restore.
    property int savedConstraintHints: 0

    // Tracks whether we have saved `savedConstraintHints` and applied overrides.
    property bool overridesApplied: false

    // Counts startup retry ticks so polling stops once the panel finishes loading.
    property int retryCount: 0

    // Render the tiny icon representation (never an expanded popup) when shown in Edit Mode.
    preferredRepresentation: compactRepresentation

    // What:     `compactRepresentation: Kirigami.Icon { ... }` assigns a
    //           declarative UI component as the widget's panel representation.
    // Why:      Gives Panel Edit Mode a clean, clickable icon handle to drag or remove.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // compactRepresentation = new Kirigami.Icon({
    //   source: "view-grid-symbolic",
    //   implicitWidth: Kirigami.Units.iconSizes.small,
    //   implicitHeight: Kirigami.Units.iconSizes.small,
    // });
    // ```
    compactRepresentation: Kirigami.Icon {
        source: "view-grid-symbolic"
        implicitWidth: Kirigami.Units.iconSizes.small
        implicitHeight: Kirigami.Units.iconSizes.small
    }

    // What:     `Binding { target: Plasmoid; property: "status"; ... }` sets the
    //           host `Plasma::Applet` status. In Plasma 6.8's `org.kde.panel`,
    //           `AppletContainer.visible` checks
    //           `status !== HiddenStatus || editMode`.
    // Why:      Makes this helper occupy 0px width and 0px column spacing in
    //           normal use while automatically appearing in Panel Edit Mode so
    //           it can be selected or removed. A `Binding` and not
    //           `Plasmoid.status:`, because the speed test loads this file
    //           beside stand-ins written in QML, which cannot offer an attached
    //           property; KDE's own desktop widget sets values of its applet so too.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // effect(() => { this.plasmoid.status = PlasmaCore.Types.HiddenStatus; });
    // ```
    Binding {
        target: Plasmoid
        property: "status"
        value: PlasmaCore.Types.HiddenStatus
    }

    // What:     `function readAppletObject(item)` is a plain JS function on `root`.
    //           In `org.kde.panel`, applets expose their `Plasma::Applet` as
    //           `.plasmoid` (used in `org.kde.panel`'s `Layout.fillWidth`) or
    //           attached `.Plasmoid` (used in `getMargins`).
    // Why:      Returns the `Plasma::Applet` object whichever property holds it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // function readAppletObject(item: PanelAppletItem | null): PlasmaApplet | null {
    //   if (!item) return null;
    //   return item.plasmoid ?? item.Plasmoid ?? null;
    // }
    // ```
    function readAppletObject(item) {
        if (!item) {
            return null;
        }
        return item.plasmoid || item.Plasmoid || null;
    }

    // Walks up the visual parent chain to locate `org.kde.panel`'s `currentLayout`.
    function findPanelLayout() {
        let candidate = root.parent;
        for (let hop = 0; hop < root.maxParentHops && candidate; hop += 1) {
            const kids = candidate.children;
            if (kids && kids.length > 0) {
                for (let idx = 0; idx < kids.length; idx += 1) {
                    const child = kids[idx];
                    if (child && child.applet && root.readAppletObject(child.applet)) {
                        return candidate;
                    }
                }
            }
            candidate = candidate.parent;
        }
        return null;
    }

    // Searches `layout.children` for the sibling `org.kde.plasma.systemtray` item.
    function findSystemTrayItem(layout) {
        if (!layout || !layout.children) {
            return null;
        }
        const kids = layout.children;
        for (let idx = 0; idx < kids.length; idx += 1) {
            const child = kids[idx];
            const appletItem = child ? child.applet : null;
            const appletObj = root.readAppletObject(appletItem);
            if (appletObj && appletObj.pluginName === "org.kde.plasma.systemtray") {
                return appletItem;
            }
        }
        return null;
    }

    // Computes effective row count for a horizontal tray (1 when 0 or 1 items, else 2).
    function effectiveRows(grid) {
        const count = grid.count;
        if (count <= 1) {
            return 1;
        }
        return Math.min(count, root.targetRowCount);
    }

    // Rebinds `tasksGrid` cell height and implicit width to two rows and reclaims tray margins.
    function applyTwoRowOverrides() {
        const layout = root.findPanelLayout();
        if (!layout) {
            return false;
        }
        root.panelLayout = layout;

        const systrayItem = root.findSystemTrayItem(layout);
        if (!systrayItem || !systrayItem.visibleLayout) {
            return false;
        }
        const systrayApplet = root.readAppletObject(systrayItem);
        if (!systrayApplet) {
            return false;
        }
        const tasksGrid = systrayItem.visibleLayout;

        if (root.overridesApplied && root.attachedTasksGrid === tasksGrid) {
            return true;
        }

        if (root.overridesApplied) {
            root.restoreStockBehavior();
        }

        root.attachedSystrayItem = systrayItem;
        root.attachedSystrayApplet = systrayApplet;
        root.attachedTasksGrid = tasksGrid;
        root.savedConstraintHints = systrayApplet.constraintHints;

        // Reclaim panel top/bottom margins on System Tray alone (48px height -> 24px per row).
        systrayApplet.constraintHints = root.savedConstraintHints | Plasmoid.CanFillArea;

        // What:     `Qt.binding(() => ...)` installs a live reactive property
        //           binding on an existing QML object at runtime. Whenever any
        //           QML property read inside the function changes (`height`,
        //           `count`, `autoSize`, `vertical`), Qt automatically recomputes
        //           the target property.
        // Why:      Keeps `cellHeight` accurate as tray icons appear, disappear,
        //           or the panel resizes, without polling.
        // Gotcha:   Plain assignment (`tasksGrid.cellHeight = 24`) would freeze
        //           the value and stop reacting to `count` or `height` changes.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // tasksGrid.cellHeight = computed(() => ...);
        // ```
        tasksGrid.cellHeight = Qt.binding(function computeCellHeight() {
            if (systrayItem.vertical) {
                if (tasksGrid.autoSize) {
                    const spacing = tasksGrid.gridThickness < tasksGrid.itemSize ? 0 : tasksGrid.cellSpacing;
                    return tasksGrid.itemSize + spacing;
                }
                return tasksGrid.smallSizeCellLength;
            }
            if (tasksGrid.autoSize) {
                return systrayItem.height;
            }
            return Math.floor(systrayItem.height / root.effectiveRows(tasksGrid));
        });

        // Reactive binding shrinking System Tray's requested width to match its two-row column count.
        tasksGrid.implicitWidth = Qt.binding(function computeImplicitWidth() {
            if (systrayItem.vertical) {
                return systrayItem.width;
            }
            const rows = tasksGrid.autoSize ? 1 : root.effectiveRows(tasksGrid);
            return tasksGrid.cellWidth * Math.ceil(tasksGrid.count / rows);
        });

        root.overridesApplied = true;
        return true;
    }

    // Restores Plasma 6.8's stock tray constraint hints and GridView bindings on widget removal.
    function restoreStockBehavior() {
        if (!root.overridesApplied) {
            return;
        }
        const systrayItem = root.attachedSystrayItem;
        const systrayApplet = root.attachedSystrayApplet;
        const tasksGrid = root.attachedTasksGrid;

        if (systrayApplet) {
            systrayApplet.constraintHints = root.savedConstraintHints;
        }
        if (systrayItem && tasksGrid) {
            tasksGrid.cellHeight = Qt.binding(function restoreCellHeight() {
                if (systrayItem.vertical) {
                    if (tasksGrid.autoSize) {
                        const spacing = tasksGrid.gridThickness < tasksGrid.itemSize ? 0 : tasksGrid.cellSpacing;
                        return tasksGrid.itemSize + spacing;
                    }
                    return tasksGrid.smallSizeCellLength;
                }
                return tasksGrid.autoSize
                    ? systrayItem.height
                    : Math.floor(systrayItem.height / tasksGrid.rowsOrColumns);
            });
            tasksGrid.implicitWidth = Qt.binding(function restoreImplicitWidth() {
                if (systrayItem.vertical) {
                    return systrayItem.width;
                }
                return tasksGrid.cellWidth * Math.ceil(tasksGrid.count / tasksGrid.rowsOrColumns);
            });
        }

        root.overridesApplied = false;
        root.attachedSystrayItem = null;
        root.attachedSystrayApplet = null;
        root.attachedTasksGrid = null;
    }

    // What:     `Connections { target: ...; function onXChanged() { ... } }`
    //           subscribes to Qt signals emitted by another QML object.
    // Why:      Re-runs discovery if applets are added, removed, or reordered
    //           on the panel after startup.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // panelLayout?.addEventListener("childrenChanged", () => applyTwoRowOverrides());
    // ```
    Connections {
        target: root.panelLayout
        function onChildrenChanged() {
            root.applyTwoRowOverrides();
        }
    }

    // What:     `Timer { ... }` is a Qt event-loop timer child object.
    // Why:      Retries discovery briefly at shell startup in case this helper
    //           loads before `org.kde.panel` mounts `org.kde.plasma.systemtray`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const timer = setInterval(() => { ... }, 200);
    // ```
    Timer {
        id: startupRetryTimer
        interval: 200
        repeat: true
        running: false
        onTriggered: {
            root.retryCount += 1;
            if (root.applyTwoRowOverrides() || root.retryCount >= root.maxRetryAttempts) {
                startupRetryTimer.stop();
            }
        }
    }

    // What:     `Component.onCompleted` is QML's post-mount lifecycle hook.
    // Why:      Attempts to attach immediately once the widget is parented into
    //           the panel, falling back to `startupRetryTimer` if needed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // onMount(() => { if (!applyTwoRowOverrides()) startupRetryTimer.start(); });
    // ```
    Component.onCompleted: {
        if (!root.applyTwoRowOverrides()) {
            startupRetryTimer.start();
        }
    }

    // What:     `Component.onDestruction` is QML's teardown hook, fired when
    //           the user removes this widget from the panel or Plasma shuts down.
    // Why:      Restores stock System Tray margins and layout bindings cleanly.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // onUnmount(() => { startupRetryTimer.stop(); restoreStockBehavior(); });
    // ```
    Component.onDestruction: {
        startupRetryTimer.stop();
        root.restoreStockBehavior();
    }
}
