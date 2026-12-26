// SPDX-FileCopyrightText: 2026 Leven OS contributors
// SPDX-License-Identifier: GPL-3.0-or-later
#include "clipboard.h"
#include <KSystemClipboard>
#include <QCoreApplication>
#include <QFile>
#include <QGuiApplication>
#include <QImage>
#include <QMimeData>
#include <QProcess>
#include <unistd.h>

using namespace Qt::StringLiterals;

void ClipboardStore::handOver(const QString &file, bool eraseAfter)
{
    QStringList arguments{u"--clipboard"_s, file};
    if (eraseAfter)
        arguments << u"--eraseAfter"_s;
    QProcess helper;
    helper.setProgram(QCoreApplication::applicationFilePath());
    helper.setArguments(arguments);
    // Must not inherit output: a script reading the path from --background_mode would hang
    helper.setStandardInputFile(QProcess::nullDevice());
    helper.setStandardOutputFile(QProcess::nullDevice());
    helper.setStandardErrorFile(QProcess::nullDevice());
    helper.startDetached();
}

int ClipboardStore::hold(int argc, char **argv)
{
    QGuiApplication app(argc, argv);
    const auto arguments = app.arguments();
    if (arguments.size() < 3)
        return 2;
    QFile file(arguments.at(2));
    if (!file.open(QIODevice::ReadOnly))
        return 1;
    const QByteArray png = file.readAll();
    file.close();
    if (arguments.contains(u"--eraseAfter"_s))
        file.remove();
    const QImage image = QImage::fromData(png, "PNG");
    auto *clipboard = KSystemClipboard::instance();
    if (image.isNull() || !clipboard)
        return 1;
    const QString marker = u"application/x-leven-screenshot-%1"_s.arg(app.applicationPid());
    auto *data = new QMimeData;
    data->setImageData(image);
    data->setData(u"image/png"_s, png);
    data->setData(marker, "1");
    clipboard->setMimeData(data, QClipboard::Clipboard);
    QObject::connect(clipboard, &KSystemClipboard::changed, &app, [clipboard, marker](QClipboard::Mode mode) {
        const auto *d = mode == QClipboard::Clipboard ? clipboard->mimeData(mode) : nullptr;
        if (mode == QClipboard::Clipboard && !(d && d->hasFormat(marker)))
            QCoreApplication::quit();
    });
    // Normal clipboard library cleanup can hang at exit
    _exit(app.exec());
}
