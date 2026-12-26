// SPDX-FileCopyrightText: 2026 Leven OS contributors
// SPDX-License-Identifier: GPL-3.0-or-later
#pragma once
#include "screenshot.h"
#include <QPointer>
#include <QQuickItem>

class Canvas : public QQuickItem
{
    Q_OBJECT
    Q_PROPERTY(Shot *sourceRef READ sourceRef WRITE setSource NOTIFY sourceChanged)
public:
    explicit Canvas(QQuickItem *parent = nullptr) : QQuickItem(parent) { setFlag(ItemHasContents); }
    Shot *sourceRef() const { return m_originSource; }
    void setSource(Shot *z);
Q_SIGNALS:
    void sourceChanged();
protected:
    QSGNode *updatePaintNode(QSGNode *old, UpdatePaintNodeData *) override;
    void geometryChange(const QRectF &freshOne, const QRectF &former) override { QQuickItem::geometryChange(freshOne, former); update(); }
private:
    QPointer<Shot> m_originSource;
    bool m_hasNewImage = true, m_hasNewPreview = true;
};
