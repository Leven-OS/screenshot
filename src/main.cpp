// SPDX-FileCopyrightText: 2026 Leven OS contributors
// SPDX-License-Identifier: GPL-3.0-or-later
#include "canvas.h"
#include "clipboard.h"
#include "screenshot.h"
#include "launches.h"
#include <cstdio>
#include <cstring>

int main(int argc, char **argv)
{
    if (argc > 1 && std::strcmp(argv[1], "--clipboard") == 0)
        return ClipboardStore::hold(argc, argv);
    if (argc > 1 && (std::strcmp(argv[1], "--help") == 0 || std::strcmp(argv[1], "-h") == 0)) {
        std::puts("leven-screenshot [--cutout | --window | --whole] [--background_mode]");
        return 0;
    }
    return runApp(argc, argv, "screenshot", "ScreenshotApp", [](QApplication &app, QQmlApplicationEngine &engine) {
        app.setQuitOnLastWindowClosed(false);
        auto *frozen = new Frozen;
        auto *shot = new Shot(app.arguments(), frozen, &app);
        engine.addImageProvider(QStringLiteral("frozen"), frozen);
        qmlRegisterSingletonInstance("ScreenshotApp.Core", 1, 0, "Shot", shot);
        qmlRegisterType<Canvas>("ScreenshotApp.Core", 1, 0, "Canvas");
    });
}
