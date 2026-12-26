// SPDX-FileCopyrightText: 2026 Leven OS contributors
// SPDX-License-Identifier: GPL-3.0-or-later
#pragma once
#include <QString>

// Wayland clipboard needs a living process, so leven-screenshot --clipboard file holds it
namespace ClipboardStore {
// erase: the file was temporary, removed after loading
void handOver(const QString &file, bool eraseAfter = false);
int hold(int argc, char **argv);
}
