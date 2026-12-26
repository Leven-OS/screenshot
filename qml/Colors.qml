// SPDX-FileCopyrightText: 2026 Leven OS contributors
// SPDX-License-Identifier: GPL-3.0-or-later
import QtQuick
import Design

Rectangle {
    id: card
    // [{ tint, name }]
    required property var colors
    property int tint: 0
    property int thickness: 1
    signal chosenColor(int i)
    signal chosenThickness(int i)
    width: column.width + 2 * Tokens.space2; height: column.height + 2 * Tokens.space2
    radius: Tokens.radiusM; color: Tokens.raised; border { width: 1; color: Tokens.margin }
    MouseArea { anchors.fill: parent; acceptedButtons: Qt.AllButtons }
    Column {
        id: column
        anchors.centerIn: parent
        spacing: Tokens.space1
        Row {
            Repeater {
                model: card.colors
                delegate: PushButton {
                    id: sample
                    required property var modelData
                    required property int index
                    width: Tokens.sizeControl; height: Tokens.sizeControl
                    chosen: card.tint === index
                    hintLabel: modelData.name
                    onTapped: card.chosenColor(index)
                    Rectangle { anchors.centerIn: parent; width: 20; height: 20; radius: Tokens.radiusS; color: sample.modelData.tint; border { width: 1; color: Tokens.margin } }
                }
            }
        }
        Row {
            Repeater {
                model: [qsTr("Thin line"), qsTr("Medium line"), qsTr("Thick line")]
                delegate: PushButton {
                    id: pathLine
                    required property string modelData
                    required property int index
                    width: 2 * Tokens.sizeControl; height: Tokens.sizeControl
                    chosen: card.thickness === index
                    hintLabel: modelData
                    onTapped: card.chosenThickness(index)
                    Rectangle { anchors.centerIn: parent; width: 32; height: [2, 5, 10][pathLine.index]; radius: height / 2; color: Tokens.text }
                }
            }
        }
    }
}
