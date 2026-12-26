// SPDX-FileCopyrightText: 2026 Leven OS contributors
// SPDX-License-Identifier: GPL-3.0-or-later
#include "canvas.h"
#include <QQuickWindow>
#include <QSGImageNode>

void Canvas::setSource(Shot *z)
{
    if (m_originSource == z)
        return;
    m_originSource = z;
    if (z) {
        connect(z, &Shot::imageChanged, this, [this] { m_hasNewImage = true; update(); });
        connect(z, &Shot::previewChanged, this, [this] { m_hasNewPreview = true; update(); });
    }
    Q_EMIT sourceChanged();
    update();
}

QSGNode *Canvas::updatePaintNode(QSGNode *old, UpdatePaintNodeData *)
{
    if (!m_originSource || m_originSource->image().isNull() || width() <= 0 || height() <= 0) {
        delete old;
        return nullptr;
    }
    auto *root = static_cast<QSGImageNode *>(old);
    if (!root) {
        root = window()->createImageNode();
        root->setOwnsTexture(true);
        root->setFiltering(QSGTexture::Linear);
        root->setMipmapFiltering(QSGTexture::Linear);
        m_hasNewImage = m_hasNewPreview = true;
    }
    if (m_hasNewImage)
        root->setTexture(window()->createTextureFromImage(m_originSource->image(), QQuickWindow::TextureHasMipmaps));
    root->setRect(boundingRect());

    auto *preview = static_cast<QSGImageNode *>(root->firstChild());
    const QImage &piece = m_originSource->preview();
    if (preview && (piece.isNull() || m_hasNewPreview)) {
        root->removeChildNode(preview);
        delete preview;
        preview = nullptr;
    }
    if (!piece.isNull()) {
        if (!preview) {
            preview = window()->createImageNode();
            preview->setOwnsTexture(true);
            preview->setFiltering(QSGTexture::Linear);
            preview->setTexture(window()->createTextureFromImage(piece));
            root->appendChildNode(preview);
        }
        const qreal k = width() / m_originSource->image().width();
        preview->setRect(QRectF(QPointF(m_originSource->previewOrigin()) * k, QSizeF(piece.size()) * k));
    }
    m_hasNewImage = m_hasNewPreview = false;
    return root;
}
