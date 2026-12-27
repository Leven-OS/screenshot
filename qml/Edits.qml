// SPDX-FileCopyrightText: 2026 Leven OS contributors
// SPDX-License-Identifier: GPL-3.0-or-later
import QtQuick
import QtQuick.Dialogs
import Design
import ScreenshotApp.Core

AppWindow {
    id: window
    title: qsTr("Screenshot")
    defaults: Qt.size(1000, 660)
    minimumWidth: 660; minimumHeight: 420
    visible: true
    onClosing: Shot.end()

    readonly property var tools: [
        { number: 0, character: "crop", hintLabel: qsTr("Crop") },
        { number: 1, character: "edit", hintLabel: qsTr("Pen") },
        { number: 2, character: "highlighter", hintLabel: qsTr("Highlighter") },
        { number: 3, character: "arrow", hintLabel: qsTr("Arrow") },
        { number: 4, character: "rectangle", hintLabel: qsTr("Rectangle") },
        { number: 5, character: "blurring", hintLabel: qsTr("Blur") }
    ]
    // Drawing colors do not depend on the theme, hence fixed sets
    readonly property var colors: [
        { tint: Tokens.closeAction, name: qsTr("Red") },
        { tint: Tokens.palettes.mint.dark.warning, name: qsTr("Yellow") },
        { tint: Tokens.palettes.mint.dark.is_on, name: qsTr("Green") },
        { tint: Tokens.palettes.blue.dark.is_on, name: qsTr("Blue") },
        { tint: Tokens.palettes.mint.dark.shadow, name: qsTr("Black") },
        { tint: Tokens.fillText, name: qsTr("White") }
    ]
    property int tool: 3
    // The highlighter keeps its own color, other tools share one
    property int lineColor: 0
    property int highlighterColor: 1
    property int thickness: 1
    readonly property int tint: tool === 2 ? highlighterColor : lineColor
    readonly property bool draw: tool >= 1 && tool <= 4
    readonly property bool finished: Shot.size.width > 0 && !Shot.erased

    function pickTool(n) { Shot.cancelStroke(); tool = n; card.visible = false }

    Shortcut { sequences: [StandardKey.Undo]; onActivated: Shot.erased ? Shot.restore() : Shot.back() }
    Shortcut { sequences: ["Ctrl+Shift+Z", "Ctrl+Y"]; onActivated: Shot.again() }
    Shortcut { sequences: [StandardKey.Copy]; onActivated: Shot.copy() }
    Shortcut { sequences: ["Ctrl+S", "Ctrl+Shift+S"]; enabled: window.finished; onActivated: window.saveAs() }
    Shortcut { sequence: "Delete"; onActivated: Shot.erase() }
    Shortcut { sequences: ["Ctrl+W", "Ctrl+Q"]; onActivated: window.close() }
    Shortcut { sequence: "Escape"; onActivated: { if (card.visible) card.visible = false; else { dragging.cancelled = true; Shot.cancelStroke() } } }

    function saveAs() { saveDialog.selectedFile = Shot.suggestedPath(); saveDialog.open() }

    ToolbarRow {
        id: toolRow
        Row {
            id: toLeft
            anchors.verticalCenter: parent.verticalCenter
            Repeater {
                model: window.tools
                delegate: IconButton {
                    required property var modelData
                    character: modelData.character; hintLabel: modelData.hintLabel
                    enabled: window.finished
                    chosen: window.tool === modelData.number
                    onTapped: window.pickTool(modelData.number)
                }
            }
            Item { width: Tokens.space3; height: 1 }
            PushButton {
                id: colorButton
                width: Tokens.sizeControl; height: Tokens.sizeControl
                enabled: window.finished && window.draw; opacity: enabled ? 1 : 0.4
                tooltip: !card.visible
                hintLabel: qsTr("Colour and thickness")
                chosen: card.visible
                onTapped: card.visible = !card.visible
                Rectangle { anchors.centerIn: parent; width: 18; height: 18; radius: Tokens.radiusS; color: window.colors[window.tint].tint; border { width: 1; color: Tokens.text2 } }
            }
            Item { width: Tokens.space3; height: 1 }
            IconButton { character: "back"; hintLabel: qsTr("Undo"); enabled: Shot.canUndo; onTapped: Shot.back() }
            IconButton { character: "repeat"; hintLabel: qsTr("Redo"); enabled: Shot.canRedo; onTapped: Shot.again() }
        }
        Row {
            anchors { right: parent.right; verticalCenter: parent.verticalCenter }
            spacing: Tokens.space2
            TextButton { main: true; text: qsTr("Copy"); enabled: window.finished; onTapped: Shot.copy() }
            TextButton { text: qsTr("Save as…"); enabled: window.finished; onTapped: window.saveAs() }
            IconButton { character: "trash"; hintLabel: qsTr("Delete"); enabled: window.finished; onTapped: Shot.erase() }
        }
    }

    Notice {
        id: notice
        anchors { top: toolRow.bottom; left: parent.left; right: parent.right; leftMargin: Tokens.space4; rightMargin: Tokens.space4 }
        text: Shot.error
        closable: false
    }

    Item {
        id: spot
        anchors { left: parent.left; right: parent.right; top: notice.bottom; bottom: status.top; margins: Tokens.space4 }
        readonly property real imageWidth: Math.max(1, Shot.size.width)
        readonly property real imageHeight: Math.max(1, Shot.size.height)
        readonly property real ratio: Math.min(width / imageWidth, height / imageHeight, 1 / Screen.devicePixelRatio)

        Canvas {
            id: canvas
            sourceRef: Shot
            x: Math.round((parent.width - width) / 2); y: Math.round((parent.height - height) / 2)
            width: Math.round(spot.imageWidth * spot.ratio); height: Math.round(spot.imageHeight * spot.ratio)
            opacity: Shot.erased ? 0.35 : 1

            Item {
                anchors.fill: parent
                visible: window.tool === 0 && dragging.pressed && !dragging.cancelled
                readonly property color shadow: Qt.alpha(Tokens.shadow, 0.6)
                readonly property real l: Math.max(0, Math.min(dragging.od.x, dragging.ted.x))
                readonly property real t: Math.max(0, Math.min(dragging.od.y, dragging.ted.y))
                readonly property real p: Math.min(width, Math.max(dragging.od.x, dragging.ted.x))
                readonly property real d: Math.min(height, Math.max(dragging.od.y, dragging.ted.y))
                Rectangle { width: parent.width; height: parent.t; color: parent.shadow }
                Rectangle { y: parent.d; width: parent.width; height: parent.height - y; color: parent.shadow }
                Rectangle { y: parent.t; width: parent.l; height: parent.d - y; color: parent.shadow }
                Rectangle { x: parent.p; y: parent.t; width: parent.width - x; height: parent.d - y; color: parent.shadow }
            }
        }
        MouseArea {
            id: dragging
            anchors.fill: parent
            enabled: window.finished
            cursorShape: Qt.CrossCursor
            property point od
            property point ted
            property bool cancelled: false
            function pt(u) { return mapToItem(canvas, u.x, u.y) }
            onPressed: u => {
                card.visible = false
                cancelled = false
                od = ted = pt(u)
                const k = spot.imageWidth / canvas.width
                const pathLine = [3, 6, 12][window.thickness] * Shot.scaleFactor * (window.tool === 2 ? 4 : 1)
                Shot.beginStroke(window.tool, od.x * k, od.y * k, window.colors[window.tint].tint, pathLine)
                if (window.tool === 1) Shot.continueStroke(od.x * k, od.y * k)
            }
            onPositionChanged: u => {
                if (cancelled) return
                ted = pt(u)
                const k = spot.imageWidth / canvas.width
                Shot.continueStroke(ted.x * k, ted.y * k)
            }
            onReleased: if (!cancelled) Shot.endStroke()
            onCanceled: Shot.cancelStroke()
        }
    }

    StatusLine {
        id: status
        anchors.bottom: parent.bottom
        text: Shot.size.width > 0 ? Shot.size.width + " × " + Shot.size.height : ""
        toRight: Shot.erased ? qsTr("In the trash") : Shot.path ? qsTr("Saved in %1").arg(Shot.path.split("/").slice(-2, -1)[0]) : ""
    }

    Colors {
        id: card
        visible: false
        x: toLeft.x + colorButton.x + Tokens.space2; y: toolRow.height + Tokens.space1
        colors: window.colors
        tint: window.tint
        thickness: window.thickness
        onChosenColor: i => { if (window.tool === 2) window.highlighterColor = i; else window.lineColor = i }
        onChosenThickness: i => window.thickness = i
    }

    Message { id: message; anchors { horizontalCenter: parent.horizontalCenter; bottom: status.top; bottomMargin: Tokens.space3 } }
    Connections {
        target: Shot
        function onNotification(text) { message.notify(text) }
        function onFileChanged() {
            if (Shot.erased) message.notify(qsTr("The screenshot is in the trash."), qsTr("Undo"), () => Shot.restore())
        }
    }

    FileDialog {
        id: saveDialog
        title: qsTr("Save the screenshot")
        fileMode: FileDialog.SaveFile
        nameFilters: ["PNG (*.png)", "JPEG (*.jpg *.jpeg)"]
        onAccepted: Shot.saveAs(selectedFile)
    }
}
