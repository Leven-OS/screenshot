// SPDX-FileCopyrightText: 2026 Leven OS contributors
// SPDX-License-Identifier: GPL-3.0-or-later
#pragma once
#include <QDBusPendingCall>
#include <QImage>
#include <QString>
#include <QVariantList>

namespace Kwin {
struct Calling { QDBusPendingCall answer; int pipe; };
struct Capture {
    QImage image; // Format_RGBA8888_Premultiplied, empty = failed
    QString error;
    bool cancelled = false;
};
Calling call(const QString &method_name, QVariantList arguments, const QVariantMap &options, int waitSeconds = 15000);
Capture complete(const Calling &v);
}
