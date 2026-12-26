// SPDX-FileCopyrightText: 2026 Leven OS contributors
// SPDX-License-Identifier: GPL-3.0-or-later
import QtQuick
import Design
import ScreenshotApp.Core

QtObject {
    id: root
    property Instantiator overlays: Instantiator {
        model: Shot.isSelecting ? Shot.screens : []
        delegate: OverlayLayer {}
    }
    property Instantiator edits: Instantiator {
        active: Shot.edits
        delegate: Edits {}
    }
    Component.onCompleted: Shot.begin(Tokens.backdrop)
}
