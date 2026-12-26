// SPDX-FileCopyrightText: 2026 Leven OS contributors
// SPDX-License-Identifier: GPL-3.0-or-later
#include "screenshot.h"
#include "clipboard.h"
#include <LayerShellQt/Window>
#include <QCoreApplication>
#include <QDBusPendingCallWatcher>
#include <QDateTime>
#include <QDir>
#include <QFile>
#include <QFileInfo>
#include <QGuiApplication>
#include <QScreen>
#include <QStandardPaths>
#include <QTemporaryFile>
#include <cstdio>

using namespace Qt::StringLiterals;

static rust::Slice<const uint8_t> bytes(const QByteArray &b) { return {reinterpret_cast<const uint8_t *>(b.constData()), size_t(b.size())}; }
static rust::Slice<const uint8_t> bytes(const QImage &o) { return {o.constBits(), size_t(o.sizeInBytes())}; }

static QImage toQt(const core::Picture &o)
{
    return QImage(o.data().data(), int(o.breadth()), int(o.tallness()), qsizetype(o.breadth()) * 4, QImage::Format_RGBA8888_Premultiplied).copy();
}

static QVariantMap windowOptions()
{
    return {{u"native-resolution"_s, true}, {u"include-cursor"_s, false}, {u"include-decoration"_s, true}, {u"include-shadow"_s, false}};
}

QImage Frozen::requestImage(const QString &id, QSize *size, const QSize &)
{
    const QImage o = images.value(id.section(u'/', 0, 0).toInt());
    if (size)
        *size = o.size();
    return o;
}

Shot::Shot(const QStringList &arguments, Frozen *frozen, QObject *parent)
    : QObject(parent), m_whole(arguments.contains(u"--whole"_s)), m_window(arguments.contains(u"--window"_s)), m_backgroundMode(arguments.contains(u"--background_mode"_s)),
      m_frozen(frozen), m_heldLock(QStandardPaths::writableLocation(QStandardPaths::RuntimeLocation) + u"/leven-screenshot.lock"_s)
{
    m_writer.setMaxThreadCount(1);
    m_postpone.setSingleShot(true);
    m_postpone.setInterval(500);
    connect(&m_postpone, &QTimer::timeout, this, &Shot::save);
}

Shot::~Shot()
{
    m_writer.waitForDone();
}

QString Shot::folder() const
{
    return QStandardPaths::writableLocation(QStandardPaths::PicturesLocation) + u"/"_s + tr("Screenshots");
}

void Shot::shouldFinish(int code)
{
    QTimer::singleShot(0, this, [code] { QCoreApplication::exit(code); });
}

void Shot::failed(const QString &proc)
{
    qWarning().noquote() << "shot:" << proc;
    m_heldLock.unlock();
    m_isSelecting = false;
    if (m_backgroundMode)
        return shouldFinish(1);
    m_edits = true;
    setError(tr("The screenshot could not be taken. Try it again, or sign out and back in."));
    Q_EMIT statusChanged();
}

void Shot::setError(const QString &text)
{
    m_error = text;
    Q_EMIT errorChanged();
}

bool Shot::freeze_screen()
{
    m_freeze = core::freeze_screen();
    for (const QScreen *s : QGuiApplication::screens()) {
        const auto z = Kwin::complete(Kwin::call(u"CaptureScreen"_s, {s->name()}, {{u"native-resolution"_s, true}, {u"include-cursor"_s, false}}));
        const QRect g = s->geometry();
        if (z.image.isNull() || !(*m_freeze)->add(g.x(), g.y(), g.width(), g.height(), z.image.width(), z.image.height(), z.image.bytesPerLine(), bytes(z.image))) {
            failed(z.error);
            return false;
        }
        m_screens << QVariantMap{{u"index"_s, int(m_frozen->images.size())}, {u"label"_s, s->name()}, {u"x"_s, g.x()}, {u"y"_s, g.y()}, {u"breadth"_s, g.width()}, {u"tallness"_s, g.height()}};
        m_frozen->images << z.image;
        m_areas << g;
    }
    return !m_areas.isEmpty();
}

void Shot::begin(const QColor &backdrop)
{
    m_backdrop = backdrop;
    // A second key press must not stack overlays
    if (!m_heldLock.tryLock(0))
        return shouldFinish(0);
    if (m_window)
        return capturedWindow(Kwin::complete(Kwin::call(u"CaptureActiveWindow"_s, {}, windowOptions())));
    if (!freeze_screen())
        return;
    if (m_whole) {
        QRect everything;
        for (const QRect &g : std::as_const(m_areas))
            everything |= g;
        return cutOut(everything);
    }
    m_isSelecting = true;
    Q_EMIT statusChanged();
}

void Shot::enqueue(QQuickWindow *window, const QString &screen)
{
    auto *v = LayerShellQt::Window::get(window);
    v->setScope(u"shot"_s);
    v->setLayer(LayerShellQt::Window::LayerOverlay);
    v->setAnchors(LayerShellQt::Window::Anchors(LayerShellQt::Window::AnchorTop) | LayerShellQt::Window::AnchorBottom | LayerShellQt::Window::AnchorLeft
                  | LayerShellQt::Window::AnchorRight);
    v->setExclusiveZone(-1);
    v->setKeyboardInteractivity(LayerShellQt::Window::KeyboardInteractivityExclusive);
    v->setWantsToBeOnActiveScreen(false);
    for (QScreen *s : QGuiApplication::screens())
        if (s->name() == screen) {
            window->setScreen(s);
            v->setScreen(s);
        }
}

void Shot::press(qreal x, qreal y)
{
    m_since = m_to = QPointF(x, y);
    m_dragging = true;
    Q_EMIT selectionChanged();
}

void Shot::drag(qreal x, qreal y)
{
    if (!m_dragging)
        return;
    m_to = QPointF(x, y);
    Q_EMIT selectionChanged();
}

QSize Shot::selectionDimensions() const
{
    if (!m_dragging || !m_freeze)
        return {};
    const QRectF v = selection();
    const auto r = (*m_freeze)->size(v.x(), v.y(), v.width(), v.height());
    return QSize(int(r.breadth), int(r.tallness));
}

void Shot::release()
{
    if (!m_dragging)
        return;
    const QRectF v = selection();
    m_dragging = false;
    Q_EMIT selectionChanged();
    if (v.width() >= 4 && v.height() >= 4)
        cutOut(v);
}

void Shot::wholeScreen(const QString &screen)
{
    for (const QScreen *s : QGuiApplication::screens())
        if (s->name() == screen)
            return cutOut(s->geometry());
}

void Shot::cutOut(const QRectF &o)
{
    try {
        auto image = (*m_freeze)->cutout(o.x(), o.y(), o.width(), o.height());
        const qreal scaleFactor = image->breadth() / qMax(1.0, o.width());
        done(std::move(image), scaleFactor);
    } catch (const std::exception &e) {
        failed(QString::fromUtf8(e.what()));
    }
}

void Shot::pickWindow()
{
    m_isSelecting = false;
    Q_EMIT statusChanged();
    // The overlay must leave the screen before KWin lets a window be clicked
    QTimer::singleShot(300, this, [this] {
        const auto v = Kwin::call(u"CaptureInteractive"_s, {uint(0)}, windowOptions(), 10 * 60 * 1000);
        auto *waiter = new QDBusPendingCallWatcher(v.answer, this);
        connect(waiter, &QDBusPendingCallWatcher::finished, this, [this, v, waiter] {
            waiter->deleteLater();
            capturedWindow(Kwin::complete(v));
        });
    });
}

void Shot::capturedWindow(const Kwin::Capture &z)
{
    if (z.cancelled) {
        if (m_screens.isEmpty())
            return shouldFinish(1);
        m_isSelecting = true;
        Q_EMIT statusChanged();
        return;
    }
    if (z.image.isNull())
        return failed(z.error);
    try {
        done(core::window_image(z.image.width(), z.image.height(), z.image.bytesPerLine(), bytes(z.image), m_backdrop.red(), m_backdrop.green(), m_backdrop.blue()),
               QGuiApplication::primaryScreen()->devicePixelRatio());
    } catch (const std::exception &e) {
        failed(QString::fromUtf8(e.what()));
    }
}

void Shot::done(rust::Box<core::Picture> image, qreal scaleFactor)
{
    const QDateTime ted = QDateTime::currentDateTime();
    m_label = tr("Screenshot %1 at %2").arg(ted.toString(u"yyyy-MM-dd"_s), ted.toString(u"HH.mm.ss"_s)) + u".png"_s;
    m_scaleFactor = scaleFactor;
    m_doc = core::new_document(std::move(image));
    m_heldLock.unlock();
    m_isSelecting = false;
    m_freeze.reset();
    if (m_backgroundMode) {
        const auto v = write((*m_doc)->image(), 0, {}, folder(), m_label);
        if (!v.error.isEmpty()) {
            qWarning().noquote() << "shot:" << v.error;
            return shouldFinish(1);
        }
        ClipboardStore::handOver(v.path);
        std::printf("%s\n", QFile::encodeName(v.path).constData());
        std::fflush(stdout);
        return shouldFinish(0);
    }
    m_image = toQt((*m_doc)->image());
    m_edits = true;
    Q_EMIT imageChanged();
    Q_EMIT statusChanged();
    save();
}

// Empty path = new file, else our previous one is overwritten
Shot::Outcome Shot::write(const core::Picture &image, quint64 look, const QString &path, const QString &folder, const QString &label)
{
    try {
        const auto png = image.png();
        const rust::Slice<const uint8_t> data(png.data(), png.size());
        if (path.isEmpty()) {
            const auto freshOne = core::save_new(bytes(QFile::encodeName(folder)), label.toStdString(), data);
            return {QFile::decodeName(QByteArray(reinterpret_cast<const char *>(freshOne.data()), qsizetype(freshOne.size()))), {}, look};
        }
        core::replace(bytes(QFile::encodeName(path)), data);
        return {path, {}, look};
    } catch (const std::exception &e) {
        return {path, QString::fromUtf8(e.what()), look};
    }
}

void Shot::save()
{
    if (!m_doc || m_erased)
        return;
    if (m_saving)
        return m_postpone.start();
    if (!m_path.isEmpty() && !(*m_doc)->changed())
        return;
    m_saving = true;
    auto duplicate = std::make_shared<rust::Box<core::Picture>>((*m_doc)->duplicate());
    auto destination = std::make_shared<std::optional<Outcome>>();
    m_result = destination;
    m_writer.start([this, duplicate, destination, look = (*m_doc)->look(), path = m_path, folder = folder(), label = m_label] {
        *destination = write(**duplicate, look, path, folder, label);
        QMetaObject::invokeMethod(this, &Shot::take_over, Qt::QueuedConnection);
    });
}

// Takes the write result from the worker thread, safe to call repeatedly
void Shot::take_over()
{
    if (!m_result || !m_result->has_value())
        return;
    const Outcome v = **m_result;
    m_result.reset();
    m_saving = false;
    if (v.error.isEmpty()) {
        m_path = v.path;
        (*m_doc)->saved(v.look);
        setError({});
        Q_EMIT fileChanged();
    } else {
        qWarning().noquote() << "shot:" << v.error;
        setError(tr("The screenshot could not be saved to %1. Use “Save as…” and choose another place.").arg(QDir(folder()).dirName()));
    }
    handToClipboard();
}

void Shot::completeSaving()
{
    const bool waiting = m_postpone.isActive();
    m_postpone.stop();
    m_writer.waitForDone();
    take_over();
    if (waiting) {
        save();
        m_writer.waitForDone();
        take_over();
    }
}

void Shot::handToClipboard()
{
    if (!m_path.isEmpty() && !(*m_doc)->changed())
        return ClipboardStore::handOver(m_path);
    // Not on disk, so it goes to the clipboard via a temporary file in memory
    QTemporaryFile f(QStandardPaths::writableLocation(QStandardPaths::RuntimeLocation) + u"/shot-XXXXXX.png"_s);
    f.setAutoRemove(false);
    try {
        const auto png = (*m_doc)->image().png();
        if (f.open() && f.write(reinterpret_cast<const char *>(png.data()), qint64(png.size())) == qint64(png.size()) && f.flush())
            ClipboardStore::handOver(f.fileName(), true);
    } catch (const std::exception &e) {
        qWarning() << "shot:" << e.what();
    }
}

void Shot::redraw()
{
    m_image = toQt((*m_doc)->image());
    m_preview = {};
    Q_EMIT imageChanged();
    Q_EMIT previewChanged();
}

void Shot::beginStroke(int tool, qreal x, qreal y, const QColor &tint, qreal thickness)
{
    if (!m_doc || m_erased || tool < 0 || tool > int(core::Tool::Blurring))
        return;
    m_stroke = core::Tah{core::Tool(tool), {}, uint8_t(tint.red()), uint8_t(tint.green()), uint8_t(tint.blue()), float(thickness)};
    m_stroke.body.push_back({float(x), float(y)});
    m_hasStroke = true;
}

void Shot::continueStroke(qreal x, qreal y)
{
    if (!m_hasStroke)
        return;
    m_stroke.body.push_back({float(x), float(y)});
    // Crop shows an overlay in the UI, not an image piece
    if (m_stroke.tool == core::Tool::Crop)
        return;
    const auto k = (*m_doc)->preview(m_stroke);
    m_preview = k.breadth ? QImage(k.data.data(), int(k.breadth), int(k.tallness), qsizetype(k.breadth) * 4, QImage::Format_RGBA8888_Premultiplied).copy() : QImage();
    m_previewOrigin = QPoint(int(k.x), int(k.y));
    Q_EMIT previewChanged();
}

void Shot::endStroke()
{
    if (!m_hasStroke)
        return;
    m_hasStroke = false;
    if ((*m_doc)->proved(m_stroke)) {
        redraw();
        m_postpone.start();
    } else {
        cancelStroke();
    }
}

void Shot::cancelStroke()
{
    m_hasStroke = false;
    m_preview = {};
    Q_EMIT previewChanged();
}

void Shot::back()
{
    if (!canUndo())
        return;
    (*m_doc)->back();
    redraw();
    m_postpone.start();
}

void Shot::again()
{
    if (!canRedo())
        return;
    (*m_doc)->again();
    redraw();
    m_postpone.start();
}

bool Shot::copy()
{
    if (!m_doc || m_erased)
        return false;
    // A pending write hands over the clipboard itself
    if (m_postpone.isActive() || m_saving)
        completeSaving();
    else
        handToClipboard();
    Q_EMIT notification(tr("Copied to the clipboard."));
    return true;
}

QUrl Shot::suggestedPath() const
{
    return QUrl::fromLocalFile(m_path.isEmpty() ? folder() + u"/"_s + m_label : m_path);
}

void Shot::saveAs(const QUrl &destination)
{
    QString goal = destination.toLocalFile();
    if (!m_doc || goal.isEmpty())
        return;
    QString suffix = QFileInfo(goal).suffix().toLower();
    // The suffix is added after the overwrite question, so it must not replace another file
    const bool supplemented = suffix != u"png" && suffix != u"jpg" && suffix != u"jpeg";
    if (supplemented) {
        goal += u".png"_s;
        suffix = u"png"_s;
    }
    try {
        const auto data = suffix == u"png" ? (*m_doc)->image().png() : (*m_doc)->image().jpeg();
        if (supplemented) {
            const QFileInfo c(goal);
            const auto v = core::save_new(bytes(QFile::encodeName(c.path())), c.fileName().toStdString(), {data.data(), data.size()});
            goal = QFile::decodeName(QByteArray(reinterpret_cast<const char *>(v.data()), qsizetype(v.size())));
        } else {
            core::replace(bytes(QFile::encodeName(goal)), {data.data(), data.size()});
        }
        setError({});
        Q_EMIT notification(tr("Saved as %1.").arg(QFileInfo(goal).fileName()));
    } catch (const std::exception &e) {
        qWarning() << "shot:" << e.what();
        setError(tr("%1 could not be saved there. Choose another place.").arg(QFileInfo(goal).fileName()));
    }
}

void Shot::erase()
{
    if (!m_doc || m_erased)
        return;
    cancelStroke();
    completeSaving();
    m_inTrash.clear();
    if (!m_path.isEmpty() && QFile::exists(m_path) && !QFile::moveToTrash(m_path, &m_inTrash))
        return setError(tr("The screenshot could not be moved to the trash."));
    m_erased = true;
    Q_EMIT fileChanged();
    Q_EMIT imageChanged();
}

void Shot::restore()
{
    if (!m_erased)
        return;
    if (!m_inTrash.isEmpty()) {
        if (!QFile::rename(m_inTrash, m_path))
            return setError(tr("The screenshot could not be taken back from the trash."));
        const QFileInfo v(m_inTrash);
        QFile::remove(v.dir().filePath(u"../info/"_s + v.fileName() + u".trashinfo"_s));
    }
    m_erased = false;
    Q_EMIT fileChanged();
    Q_EMIT imageChanged();
}

void Shot::cancel()
{
    m_dragging = false;
    m_isSelecting = false;
    Q_EMIT statusChanged();
    shouldFinish(m_backgroundMode ? 1 : 0);
}

void Shot::end()
{
    if (m_doc)
        completeSaving();
    QCoreApplication::quit();
}
