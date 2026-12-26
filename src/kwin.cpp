// SPDX-FileCopyrightText: 2026 Leven OS contributors
// SPDX-License-Identifier: GPL-3.0-or-later
#include "kwin.h"
#include <QDBusArgument>
#include <QDBusConnection>
#include <QDBusMessage>
#include <QDBusUnixFileDescriptor>
#include <cerrno>
#include <fcntl.h>
#include <poll.h>
#include <unistd.h>

using namespace Qt::StringLiterals;

Kwin::Calling Kwin::call(const QString &method_name, QVariantList arguments, const QVariantMap &options, int waitSeconds)
{
    int line_endings[2] = {-1, -1};
    if (pipe2(line_endings, O_CLOEXEC) != 0)
        return {QDBusPendingCall::fromError(QDBusError(QDBusError::Failed, qt_error_string(errno))), -1};
    auto message = QDBusMessage::createMethodCall(u"org.kde.KWin"_s, u"/org/kde/KWin/ScreenShot2"_s, u"org.kde.KWin.ScreenShot2"_s, method_name);
    arguments << options << QVariant::fromValue(QDBusUnixFileDescriptor(line_endings[1]));
    message.setArguments(arguments);
    auto answer = QDBusConnection::sessionBus().asyncCall(message, waitSeconds);
    close(line_endings[1]);
    return {answer, line_endings[0]};
}

Kwin::Capture Kwin::complete(const Calling &v)
{
    Capture ven;
    QDBusPendingCall answer = v.answer;
    answer.waitForFinished();
    const auto end = [&](const QString &error) {
        if (v.pipe >= 0)
            close(v.pipe);
        ven.error = error;
        return ven;
    };
    if (answer.isError()) {
        ven.cancelled = answer.error().name().endsWith(u".Cancelled"_s);
        return end(answer.error().name() + u": "_s + answer.error().message());
    }
    const auto arguments = answer.reply().arguments();
    const auto description = arguments.isEmpty() ? QVariantMap() : qdbus_cast<QVariantMap>(arguments.first());
    const int breadth = description.value(u"width"_s).toInt(), tallness = description.value(u"height"_s).toInt(), line = description.value(u"stride"_s).toInt();
    const int kind = description.value(u"format"_s).toInt();
    if (breadth <= 0 || tallness <= 0 || line < breadth || qint64(line) * tallness > (1LL << 30) || kind <= QImage::Format_Invalid || kind >= QImage::NImageFormats)
        return end(u"KWin sent an invalid image description"_s);
    QByteArray data(qsizetype(line) * tallness, Qt::Uninitialized);
    for (qsizetype installedApps = 0; installedApps < data.size();) {
        pollfd p{v.pipe, POLLIN, 0};
        const int r = poll(&p, 1, 10000);
        if (r < 0 && errno == EINTR)
            continue;
        const ssize_t n = r > 0 ? read(v.pipe, data.data() + installedApps, size_t(data.size() - installedApps)) : -1;
        if (n <= 0)
            return end(u"image from KWin did not arrive whole"_s);
        installedApps += n;
    }
    const QImage raw(reinterpret_cast<const uchar *>(data.constData()), breadth, tallness, line, QImage::Format(kind));
    ven.image = raw.convertToFormat(QImage::Format_RGBA8888_Premultiplied);
    // convertToFormat may return a view into data that soon disappears
    ven.image.detach();
    return end({});
}
