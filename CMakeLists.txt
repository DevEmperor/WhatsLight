cmake_minimum_required(VERSION 3.25)
file(STRINGS VERSION WHATSLIGHT_VERSION LIMIT_COUNT 1)
set_property(DIRECTORY APPEND PROPERTY CMAKE_CONFIGURE_DEPENDS VERSION)
project(whatslight VERSION ${WHATSLIGHT_VERSION} LANGUAGES CXX)

set(CMAKE_CXX_STANDARD 23)
set(CMAKE_CXX_STANDARD_REQUIRED ON)
if(NOT CMAKE_BUILD_TYPE)
    set(CMAKE_BUILD_TYPE RelWithDebInfo)
endif()

option(WHATSLIGHT_DEVELOPMENT "Build the program that measures the message list, and let scripts use the demo" OFF)
option(WHATSLIGHT_TRANSCRIPTION "Build the program that turns voice messages into text" ON)
set(WHATSLIGHT_CARGO_DIR "${CMAKE_BINARY_DIR}/cargo" CACHE PATH "Where cargo puts its files")
set(WHATSLIGHT_CARGO_PROFILE "release" CACHE STRING "dev builds faster, release runs faster")

include(GNUInstallDirs)
find_package(Qt6 6.8 REQUIRED COMPONENTS Core DBus Gui Network Widgets Quick QuickControls2 Svg Multimedia)
# Only for the place of the window on Wayland, see app/desktop/windowplace.cpp. Older ones of Qt bring it with Gui.
find_package(Qt6GuiPrivate QUIET)
find_package(KF6Notifications REQUIRED)
find_package(KF6StatusNotifierItem REQUIRED)
find_package(KF6WindowSystem REQUIRED)
find_package(KF6DBusAddons REQUIRED)
find_package(KF6GlobalAccel REQUIRED)
find_package(PkgConfig REQUIRED)
pkg_check_modules(NATIVE REQUIRED IMPORTED_TARGET wayland-client libwebp libwebpdemux libwebpmux libpipewire-0.3 alsa icu-uc hunspell)
qt_standard_project_setup(REQUIRES 6.8)
qt_policy(SET QTP0004 NEW)

add_compile_options(-Wall -Wextra)
add_compile_definitions(QT_NO_CAST_TO_ASCII QT_NO_KEYWORDS WHATSLIGHT_VERSION="${WHATSLIGHT_VERSION}")

# The Rust part. Cargo knows best what changed, so it is asked with every build.
if(WHATSLIGHT_CARGO_PROFILE STREQUAL "dev")
    set(CARGO_OUTPUT "${WHATSLIGHT_CARGO_DIR}/debug/libwhatslight_core.a")
else()
    set(CARGO_OUTPUT "${WHATSLIGHT_CARGO_DIR}/${WHATSLIGHT_CARGO_PROFILE}/libwhatslight_core.a")
endif()
add_custom_target(whatslight_cargo
    COMMAND cargo build --locked --package whatslight-core --lib --profile ${WHATSLIGHT_CARGO_PROFILE} --target-dir "${WHATSLIGHT_CARGO_DIR}"
    WORKING_DIRECTORY "${CMAKE_SOURCE_DIR}"
    BYPRODUCTS "${CARGO_OUTPUT}"
    USES_TERMINAL
    COMMENT "Building the Rust core"
)
# The transcription helper is a program of its own, so its memory is free again when it ends. After the core, two cargo
# runs would wait for each other anyway.
if(WHATSLIGHT_TRANSCRIPTION)
    cmake_path(REPLACE_FILENAME CARGO_OUTPUT whatslight-ai OUTPUT_VARIABLE HELPER_OUTPUT)
    add_custom_target(whatslight_ai ALL
        COMMAND ${CMAKE_COMMAND} -E env "WHATSLIGHT_LIBRARIES=${CMAKE_BINARY_DIR}/ai" --
            cargo build --locked --package whatslight-ai --profile ${WHATSLIGHT_CARGO_PROFILE} --target-dir "${WHATSLIGHT_CARGO_DIR}"
        COMMAND ${CMAKE_COMMAND} -E copy_if_different "${HELPER_OUTPUT}" "${CMAKE_BINARY_DIR}/ai/whatslight-ai"
        WORKING_DIRECTORY "${CMAKE_SOURCE_DIR}"
        BYPRODUCTS "${HELPER_OUTPUT}" "${CMAKE_BINARY_DIR}/ai/whatslight-ai"
        DEPENDS whatslight_cargo
        USES_TERMINAL
        COMMENT "Building the transcription helper"
    )
    # With its libraries, see ai/build.rs
    install(DIRECTORY "${CMAKE_BINARY_DIR}/ai/" DESTINATION lib/whatslight USE_SOURCE_PERMISSIONS)
endif()
add_library(whatslight_core STATIC IMPORTED)
set_target_properties(whatslight_core PROPERTIES IMPORTED_LOCATION "${CARGO_OUTPUT}")
# The engine brings its own OpenSSL. Its symbols stay inside, Qt loads the one of the system.
target_link_options(whatslight_core INTERFACE "LINKER:--exclude-libs,ALL")
target_link_libraries(whatslight_core INTERFACE PkgConfig::NATIVE stdc++ gcc_s util rt pthread m dl)

set_source_files_properties(qml/Looks.qml qml/Theme.qml qml/Tones.qml qml/Ui.qml PROPERTIES QT_QML_SINGLETON_TYPE TRUE)
file(GLOB WHATSLIGHT_QML RELATIVE ${CMAKE_CURRENT_SOURCE_DIR} CONFIGURE_DEPENDS qml/*.qml)
file(GLOB WHATSLIGHT_RESOURCES RELATIVE ${CMAKE_CURRENT_SOURCE_DIR} CONFIGURE_DEPENDS icons/*.svg icons/app/*.svg sounds/*.wav)

qt_add_library(whatslight_ui STATIC)
qt_add_qml_module(whatslight_ui
    URI WhatsLight
    RESOURCE_PREFIX /qt/qml
    IMPORTS QtMultimedia
    DEPENDENCIES QtQuick
    QML_FILES ${WHATSLIGHT_QML}
    RESOURCES ${WHATSLIGHT_RESOURCES}
    SOURCES
        app/core/core.cpp app/core/core.h
        app/core/emojimodel.cpp app/core/emojimodel.h
        app/core/whatslight_core.h
        app/core/rowmodel.cpp app/core/rowmodel.h
        app/desktop/callsession.cpp app/desktop/callsession.h
        app/desktop/chatsearch.cpp app/desktop/chatsearch.h
        app/desktop/chatwindows.cpp app/desktop/chatwindows.h
        app/desktop/composerformat.cpp app/desktop/composerformat.h
        app/desktop/desktop.cpp app/desktop/desktop.h
        app/desktop/globalkeys.cpp app/desktop/globalkeys.h
        app/desktop/guard.cpp app/desktop/guard.h
        app/desktop/installation.cpp app/desktop/installation.h
        app/desktop/mediakeys.cpp app/desktop/mediakeys.h
        app/desktop/outbox.cpp app/desktop/outbox.h
        app/desktop/pictureeditor.cpp app/desktop/pictureeditor.h
        app/desktop/placesearch.cpp app/desktop/placesearch.h
        app/desktop/pressoutside.cpp app/desktop/pressoutside.h
        app/desktop/savings.cpp app/desktop/savings.h
        app/desktop/spelling.cpp app/desktop/spelling.h
        app/desktop/traymenu.cpp app/desktop/traymenu.h
        app/desktop/updater.cpp app/desktop/updater.h
        app/desktop/windowplace.cpp app/desktop/windowplace.h
        app/desktop/words.cpp app/desktop/words.h
        app/pictures/animatedpicture.cpp app/pictures/animatedpicture.h
        app/pictures/callvideo.cpp app/pictures/callvideo.h
        app/pictures/paper.cpp app/pictures/paper.h
        app/pictures/personpicture.cpp app/pictures/personpicture.h
        app/pictures/pictureprovider.cpp app/pictures/pictureprovider.h
        app/timeline/excerpt.cpp app/timeline/excerpt.h
        app/timeline/glide.cpp app/timeline/glide.h
        app/timeline/livetimeline.cpp app/timeline/livetimeline.h
        app/timeline/message.h
        app/timeline/messagedata.cpp app/timeline/messagedata.h
        app/timeline/messagetext.cpp app/timeline/messagetext.h
        app/timeline/rowheights.cpp app/timeline/rowheights.h
        app/timeline/smoothscroll.cpp app/timeline/smoothscroll.h
        app/timeline/timelinesource.h
        app/timeline/timelineview.cpp app/timeline/timelineview.h
        app/timeline/waveform.cpp app/timeline/waveform.h
)
# What the AppImage puts into the menus, and what updates need: see app/desktop/installation.cpp and updater.cpp
set_source_files_properties(packaging/whatslight.notifyrc PROPERTIES QT_RESOURCE_ALIAS whatslight.notifyrc)
qt_add_resources(whatslight_ui notifications PREFIX /knotifications6 FILES packaging/whatslight.notifyrc)
qt_add_resources(whatslight_ui desktop PREFIX /desktop BASE packaging FILES
    packaging/net.devemperor.whatslight.desktop
    packaging/net.devemperor.whatslight.window.desktop
    packaging/net.devemperor.whatslight.search.desktop
    packaging/whatslight-send.desktop
    packaging/release-key.der
)
qt_add_resources(whatslight_ui news PREFIX /desktop FILES CHANGELOG.md)
# Written by tools/dictionaries.py, read by app/desktop/spelling.cpp
qt_add_resources(whatslight_ui dictionaries PREFIX /desktop BASE app/desktop FILES app/desktop/dictionaries.tsv)
target_include_directories(whatslight_ui PUBLIC app app/core app/desktop app/pictures app/timeline)
target_link_libraries(whatslight_ui PUBLIC
    Qt6::Core Qt6::DBus Qt6::Gui Qt6::Network Qt6::Widgets Qt6::Quick Qt6::QuickControls2 Qt6::Svg Qt6::Multimedia
    KF6::GlobalAccel KF6::Notifications KF6::StatusNotifierItem KF6::WindowSystem
    whatslight_core
)
target_link_libraries(whatslight_ui PRIVATE Qt6::GuiPrivate)
target_precompile_headers(whatslight_ui PRIVATE <QtCore/QtCore> <QtQml/QtQml>)
add_dependencies(whatslight_ui whatslight_cargo)

qt_add_executable(whatslight
    app/main.cpp
    app/demo/demoimages.cpp app/demo/demoimages.h
)
target_link_libraries(whatslight PRIVATE whatslight_ui whatslight_uiplugin KF6::DBusAddons)

if(WHATSLIGHT_DEVELOPMENT)
    find_package(Qt6 REQUIRED COMPONENTS Test)
    target_sources(whatslight PRIVATE app/demo/hand.cpp app/demo/hand.h)
    target_compile_definitions(whatslight PRIVATE WHATSLIGHT_DEVELOPMENT)
    target_link_libraries(whatslight PRIVATE Qt6::Test)
    qt_add_executable(whatslight-benchmark
        app/demo/main.cpp
        app/demo/benchmark.cpp app/demo/benchmark.h
        app/demo/demochat.cpp app/demo/demochat.h
        app/demo/demoimages.cpp app/demo/demoimages.h
    )
    target_link_libraries(whatslight-benchmark PRIVATE whatslight_ui whatslight_uiplugin)
    qt_add_executable(whatslight-desktop-test
        tests/desktop.cpp
        app/desktop/callsession.cpp app/desktop/callsession.h
        app/desktop/globalkeys.cpp app/desktop/globalkeys.h
        app/desktop/guard.cpp app/desktop/guard.h
        app/desktop/mediakeys.cpp app/desktop/mediakeys.h
        app/desktop/outbox.cpp app/desktop/outbox.h
        app/desktop/savings.cpp app/desktop/savings.h
        app/timeline/glide.cpp app/timeline/glide.h
    )
    target_include_directories(whatslight-desktop-test PRIVATE app/desktop app/timeline)
    target_link_libraries(whatslight-desktop-test PRIVATE Qt6::DBus Qt6::Gui Qt6::Widgets Qt6::Quick Qt6::Test KF6::GlobalAccel)
endif()

install(TARGETS whatslight RUNTIME DESTINATION ${CMAKE_INSTALL_BINDIR})
install(FILES packaging/net.devemperor.whatslight.desktop DESTINATION ${CMAKE_INSTALL_DATADIR}/applications)
install(FILES packaging/net.devemperor.whatslight.metainfo.xml DESTINATION ${CMAKE_INSTALL_DATADIR}/metainfo)
install(FILES packaging/whatslight.notifyrc DESTINATION ${CMAKE_INSTALL_DATADIR}/knotifications6)
# A key of the desktop that also starts WhatsLight
install(FILES packaging/net.devemperor.whatslight.window.desktop DESTINATION ${CMAKE_INSTALL_DATADIR}/kglobalaccel)
# Started by that key, WhatsLight runs under the name of the file, and the System Monitor of KDE only looks for its name
# and icon among the programs. So it is there too, but not in the menu.
set_property(DIRECTORY APPEND PROPERTY CMAKE_CONFIGURE_DEPENDS packaging/net.devemperor.whatslight.window.desktop)
file(READ packaging/net.devemperor.whatslight.window.desktop WINDOW_KEY)
string(REPLACE "Type=Application\n" "Type=Application\nNoDisplay=true\n" WINDOW_KEY "${WINDOW_KEY}")
file(WRITE ${CMAKE_CURRENT_BINARY_DIR}/applications/net.devemperor.whatslight.window.desktop "${WINDOW_KEY}")
install(FILES ${CMAKE_CURRENT_BINARY_DIR}/applications/net.devemperor.whatslight.window.desktop DESTINATION ${CMAKE_INSTALL_DATADIR}/applications)
# Chats in the search of the start menu
install(FILES packaging/net.devemperor.whatslight.search.desktop DESTINATION ${CMAKE_INSTALL_DATADIR}/krunner/dbusplugins RENAME net.devemperor.whatslight.desktop)
install(FILES packaging/whatslight-send.desktop DESTINATION ${CMAKE_INSTALL_DATADIR}/kio/servicemenus)
install(FILES icons/app/whatslight.svg DESTINATION ${CMAKE_INSTALL_DATADIR}/icons/hicolor/scalable/apps RENAME net.devemperor.whatslight.svg)
# For a tray in one colour, see Desktop::refreshTray for the names
foreach(ICON tray-symbolic tray-unread-symbolic tray-quiet-symbolic tray-quiet-unread-symbolic)
    install(FILES icons/app/${ICON}.svg DESTINATION ${CMAKE_INSTALL_DATADIR}/icons/hicolor/symbolic/apps RENAME net.devemperor.whatslight-${ICON}.svg)
endforeach()
