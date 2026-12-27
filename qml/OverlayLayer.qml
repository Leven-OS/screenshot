// SPDX-FileCopyrightText: 2026 Leven OS contributors
// SPDX-License-Identifier: GPL-3.0-or-later
import QtQuick
import Design
import ScreenshotApp.Core

// One frozen screen with dimming, selection and a small toolbar at the top
Window {
    id: overlayLayer
    required property var modelData
    flags: Qt.FramelessWindowHint
    color: "transparent"
    width: modelData.breadth; height: modelData.tallness
    Component.onCompleted: { Shot.enqueue(overlayLayer, modelData.label); visible = true }

    readonly property rect v: Shot.selection
    readonly property real vl: Math.max(0, Math.min(width, v.x - modelData.x))
    readonly property real vt: Math.max(0, Math.min(height, v.y - modelData.y))
    readonly property real vp: Math.max(0, Math.min(width, v.x + v.width - modelData.x))
    readonly property real vd: Math.max(0, Math.min(height, v.y + v.height - modelData.y))
    readonly property bool chosenCount: Shot.dragging && vp > vl && vd > vt
    readonly property color shadow: Qt.alpha(Tokens.shadow, 0.5)

    Image { anchors.fill: parent; source: "image://frozen/" + overlayLayer.modelData.index; cache: false }

    Rectangle { visible: !overlayLayer.chosenCount; anchors.fill: parent; color: overlayLayer.shadow }
    Item {
        anchors.fill: parent; visible: overlayLayer.chosenCount
        Rectangle { width: parent.width; height: overlayLayer.vt; color: overlayLayer.shadow }
        Rectangle { y: overlayLayer.vd; width: parent.width; height: parent.height - y; color: overlayLayer.shadow }
        Rectangle { y: overlayLayer.vt; width: overlayLayer.vl; height: overlayLayer.vd - y; color: overlayLayer.shadow }
        Rectangle { x: overlayLayer.vp; y: overlayLayer.vt; width: parent.width - x; height: overlayLayer.vd - y; color: overlayLayer.shadow }
        Rectangle { x: overlayLayer.vl - 1; y: overlayLayer.vt - 1; width: overlayLayer.vp - x + 1; height: overlayLayer.vd - y + 1; color: "transparent"; border { width: 1; color: Tokens.fillText } }
    }

    MouseArea {
        anchors.fill: parent
        cursorShape: Qt.CrossCursor
        onPressed: u => Shot.press(overlayLayer.modelData.x + u.x, overlayLayer.modelData.y + u.y)
        onPositionChanged: u => Shot.drag(overlayLayer.modelData.x + u.x, overlayLayer.modelData.y + u.y)
        onReleased: Shot.release()
    }

    // Size in physical pixels at the drag end, only on the pointer's screen
    Rectangle {
        readonly property real kx: Shot.selectionEnd.x - overlayLayer.modelData.x
        readonly property real ky: Shot.selectionEnd.y - overlayLayer.modelData.y
        visible: overlayLayer.chosenCount && kx >= 0 && ky >= 0 && kx <= overlayLayer.width && ky <= overlayLayer.height
        x: Math.round(kx + 12 + width > overlayLayer.width ? kx - width - 12 : kx + 12)
        y: Math.round(ky + 12 + height > overlayLayer.height ? ky - height - 12 : ky + 12)
        width: size.implicitWidth + 2 * Tokens.space2; height: size.implicitHeight + 2 * Tokens.space1
        radius: Tokens.radiusS; color: Tokens.raised
        TextLabel { id: size; anchors.centerIn: parent; styleName: "male"; color: Tokens.text; font.features: ({ "tnum": 1 }); text: Shot.selectionDimensions.width + " × " + Shot.selectionDimensions.height }
    }

    Area {
        visible: !Shot.dragging
        anchors { horizontalCenter: parent.horizontalCenter; top: parent.top; topMargin: Tokens.space5 }
        width: series.width + 2 * Tokens.space2; height: series.height + 2 * Tokens.space2
        MouseArea { anchors.fill: parent }
        Row {
            id: series
            anchors.centerIn: parent
            spacing: Tokens.space2
            Switching {
                options: [["cutout", qsTr("Region")], ["window", qsTr("Window")], ["whole_word", qsTr("Full screen")]]
                value: "cutout"
                onChosenCount: h => h === "window" ? Shot.pickWindow() : Shot.wholeScreen(overlayLayer.modelData.label)
            }
            IconButton { character: "closeAction"; hintLabel: qsTr("Close"); onTapped: Shot.cancel() }
        }
    }

    Shortcut { sequence: "Escape"; onActivated: Shot.cancel() }
}
