# SPDX-FileCopyrightText: 2026 Project authors
# SPDX-License-Identifier: GPL-3.0-or-later
cmake_minimum_required(VERSION 3.24)
project(screenshot VERSION 26.12.8 LANGUAGES C CXX)
if(PROJECT_IS_TOP_LEVEL)
    set(PLATFORM_CASTI "")
    include(cmake/parts.cmake)
    parts(platform design)
    enable_testing()
endif()

# SPDX-FileCopyrightText: 2026 Leven OS contributors
# SPDX-License-Identifier: GPL-3.0-or-later
find_package(LayerShellQt REQUIRED)
find_package(KF6GuiAddons 6.10 REQUIRED)

# KWin allows capture only if the launcher Exec has a full path; here the build folder
set(SCREENSHOT_PROGRAM ${CMAKE_BINARY_DIR}/leven-screenshot)

apps(screenshot ScreenshotApp OWN_LAUNCHER
    FILES src/main.cpp src/screenshot.cpp src/screenshot.h src/kwin.cpp src/kwin.h src/canvas.cpp src/canvas.h src/clipboard.cpp src/clipboard.h
    QML qml/Main.qml qml/OverlayLayer.qml qml/Edits.qml qml/Colors.qml
    LIBRARIES KF6::GuiAddons LayerShellQt::Interface)
# KDE turns exceptions off, but Rust core errors arrive as rust::Error
target_compile_options(leven-screenshot PRIVATE -fexceptions)

# After installation the launcher points to the installed program
set(SCREENSHOT_PROGRAM ${KDE_INSTALL_FULL_BINDIR}/leven-screenshot)
configure_file(screenshot.desktop.in installation/${PROJECT_ID}.screenshot.desktop @ONLY)
install(FILES ${CMAKE_CURRENT_BINARY_DIR}/installation/${PROJECT_ID}.screenshot.desktop DESTINATION ${KDE_INSTALL_APPDIR})
