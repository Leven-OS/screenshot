// SPDX-FileCopyrightText: 2026 Leven OS contributors
// SPDX-License-Identifier: GPL-3.0-or-later
#pragma once
#include "kwin.h"
#include "leven-screenshot-core/src/lib.rs.h"
#include <QColor>
#include <QLockFile>
#include <QObject>
#include <QPointF>
#include <QQuickImageProvider>
#include <QQuickWindow>
#include <QRectF>
#include <QSize>
#include <QThreadPool>
#include <QTimer>
#include <QUrl>
#include <memory>
#include <optional>

class Frozen : public QQuickImageProvider
{
public:
    Frozen() : QQuickImageProvider(QQuickImageProvider::Image) {}
    QImage requestImage(const QString &id, QSize *size, const QSize &) override;
    QList<QImage> images;
};

class Shot : public QObject
{
    Q_OBJECT
    Q_PROPERTY(bool isSelecting READ isSelecting NOTIFY statusChanged)
    Q_PROPERTY(bool edits READ edits NOTIFY statusChanged)
    Q_PROPERTY(QVariantList screens READ screens NOTIFY statusChanged)
    Q_PROPERTY(bool dragging READ dragging NOTIFY selectionChanged)
    Q_PROPERTY(QRectF selection READ selection NOTIFY selectionChanged)
    Q_PROPERTY(QPointF selectionEnd READ selectionEnd NOTIFY selectionChanged)
    Q_PROPERTY(QSize selectionDimensions READ selectionDimensions NOTIFY selectionChanged)
    Q_PROPERTY(QSize size READ size NOTIFY imageChanged)
    Q_PROPERTY(qreal scaleFactor READ scaleFactor NOTIFY imageChanged)
    Q_PROPERTY(bool canUndo READ canUndo NOTIFY imageChanged)
    Q_PROPERTY(bool canRedo READ canRedo NOTIFY imageChanged)
    Q_PROPERTY(bool erased READ erased NOTIFY fileChanged)
    Q_PROPERTY(QString path READ path NOTIFY fileChanged)
    Q_PROPERTY(QString folder READ folder CONSTANT)
    Q_PROPERTY(QString error READ error NOTIFY errorChanged)
public:
    Shot(const QStringList &arguments, Frozen *frozen, QObject *parent);
    ~Shot() override;

    bool isSelecting() const { return m_isSelecting; }
    bool edits() const { return m_edits; }
    QVariantList screens() const { return m_screens; }
    bool dragging() const { return m_dragging; }
    QRectF selection() const { return m_dragging ? QRectF(m_since, m_to).normalized() : QRectF(); }
    QPointF selectionEnd() const { return m_to; }
    QSize selectionDimensions() const;
    QSize size() const { return m_image.size(); }
    qreal scaleFactor() const { return m_scaleFactor; }
    bool canUndo() const { return m_doc && !m_erased && (*m_doc)->can_undo(); }
    bool canRedo() const { return m_doc && !m_erased && (*m_doc)->can_redo(); }
    bool erased() const { return m_erased; }
    QString path() const { return m_path; }
    QString folder() const;
    QString error() const { return m_error; }

    const QImage &image() const { return m_image; }
    const QImage &preview() const { return m_preview; }
    QPoint previewOrigin() const { return m_previewOrigin; }

    Q_INVOKABLE void begin(const QColor &backdrop);
    Q_INVOKABLE void enqueue(QQuickWindow *window, const QString &screen);
    Q_INVOKABLE void press(qreal x, qreal y);
    Q_INVOKABLE void drag(qreal x, qreal y);
    Q_INVOKABLE void release();
    Q_INVOKABLE void wholeScreen(const QString &screen);
    Q_INVOKABLE void pickWindow();
    Q_INVOKABLE void cancel();
    // Editing, image pixel coordinates; the tool is a number from core::Tool
    Q_INVOKABLE void beginStroke(int tool, qreal x, qreal y, const QColor &tint, qreal thickness);
    Q_INVOKABLE void continueStroke(qreal x, qreal y);
    Q_INVOKABLE void endStroke();
    Q_INVOKABLE void cancelStroke();
    Q_INVOKABLE void back();
    Q_INVOKABLE void again();
    Q_INVOKABLE bool copy();
    Q_INVOKABLE void saveAs(const QUrl &destination);
    Q_INVOKABLE QUrl suggestedPath() const;
    Q_INVOKABLE void erase();
    Q_INVOKABLE void restore();
    Q_INVOKABLE void end();
Q_SIGNALS:
    void statusChanged();
    void selectionChanged();
    void imageChanged();
    void previewChanged();
    void fileChanged();
    void errorChanged();
    void notification(const QString &text);
private:
    struct Outcome { QString path, error; quint64 look; };
    static Outcome write(const core::Picture &image, quint64 look, const QString &path, const QString &folder, const QString &label);
    bool freeze_screen();
    void cutOut(const QRectF &area);
    void done(rust::Box<core::Picture> image, qreal scaleFactor);
    void capturedWindow(const Kwin::Capture &z);
    void failed(const QString &proc);
    void shouldFinish(int code);
    void save();
    void take_over();
    void completeSaving();
    void handToClipboard();
    void redraw();
    void setError(const QString &text);

    const bool m_whole, m_window, m_backgroundMode;
    Frozen *m_frozen;
    QColor m_backdrop;
    QLockFile m_heldLock;
    QVariantList m_screens;
    QList<QRect> m_areas;
    bool m_isSelecting = false, m_edits = false, m_dragging = false, m_erased = false, m_saving = false, m_hasStroke = false;
    QPointF m_since, m_to;
    std::optional<rust::Box<core::Freeze>> m_freeze;
    std::optional<rust::Box<core::Doc>> m_doc;
    core::Tah m_stroke{};
    QImage m_image, m_preview;
    QPoint m_previewOrigin;
    qreal m_scaleFactor = 1;
    QString m_label, m_path, m_inTrash, m_error;
    QThreadPool m_writer;
    std::shared_ptr<std::optional<Outcome>> m_result;
    QTimer m_postpone;
};
