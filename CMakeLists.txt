cmake_minimum_required(VERSION 3.25)
file(STRINGS VERSION HOMILIA_VERSION LIMIT_COUNT 1)
set_property(DIRECTORY APPEND PROPERTY CMAKE_CONFIGURE_DEPENDS VERSION)
project(homilia VERSION ${HOMILIA_VERSION} LANGUAGES CXX)

set(CMAKE_CXX_STANDARD 23)
set(CMAKE_CXX_STANDARD_REQUIRED ON)
if(NOT CMAKE_BUILD_TYPE)
    set(CMAKE_BUILD_TYPE RelWithDebInfo)
endif()

option(HOMILIA_DEVELOPMENT "Build the program that measures the message list, and let scripts use the demo" OFF)
option(HOMILIA_TRANSCRIPTION "Build the program that turns voice messages into text" ON)
set(HOMILIA_CARGO_DIR "${CMAKE_BINARY_DIR}/cargo" CACHE PATH "Where cargo puts its files")
set(HOMILIA_CARGO_PROFILE "release" CACHE STRING "dev builds faster, release runs faster")

include(GNUInstallDirs)
find_package(Qt6 6.8 REQUIRED COMPONENTS Core Gui Widgets Quick QuickControls2 Svg Multimedia)
find_package(KF6Notifications REQUIRED)
find_package(KF6StatusNotifierItem REQUIRED)
find_package(KF6WindowSystem REQUIRED)
find_package(KF6DBusAddons REQUIRED)
find_package(KF6Sonnet REQUIRED)
find_package(PkgConfig REQUIRED)
pkg_check_modules(NATIVE REQUIRED IMPORTED_TARGET wayland-client libwebp libwebpdemux libwebpmux libpipewire-0.3 alsa)
qt_standard_project_setup(REQUIRES 6.8)
qt_policy(SET QTP0004 NEW)

add_compile_options(-Wall -Wextra)
add_compile_definitions(QT_NO_CAST_TO_ASCII QT_NO_KEYWORDS HOMILIA_VERSION="${HOMILIA_VERSION}")

# The Rust part. Cargo knows best what changed, so it is asked with every build.
if(HOMILIA_CARGO_PROFILE STREQUAL "dev")
    set(CARGO_OUTPUT "${HOMILIA_CARGO_DIR}/debug/libhomilia_core.a")
else()
    set(CARGO_OUTPUT "${HOMILIA_CARGO_DIR}/${HOMILIA_CARGO_PROFILE}/libhomilia_core.a")
endif()
add_custom_target(homilia_cargo
    COMMAND cargo build --locked --package homilia-core --lib --profile ${HOMILIA_CARGO_PROFILE} --target-dir "${HOMILIA_CARGO_DIR}"
    WORKING_DIRECTORY "${CMAKE_SOURCE_DIR}"
    BYPRODUCTS "${CARGO_OUTPUT}"
    USES_TERMINAL
    COMMENT "Building the Rust core"
)
# The transcription helper is a program of its own, so its memory is free again when it ends. After the core, two cargo
# runs would wait for each other anyway.
if(HOMILIA_TRANSCRIPTION)
    cmake_path(REPLACE_FILENAME CARGO_OUTPUT homilia-ai OUTPUT_VARIABLE HELPER_OUTPUT)
    add_custom_target(homilia_ai ALL
        COMMAND cargo build --locked --package homilia-ai --profile ${HOMILIA_CARGO_PROFILE} --target-dir "${HOMILIA_CARGO_DIR}"
        COMMAND ${CMAKE_COMMAND} -E copy_if_different "${HELPER_OUTPUT}" "${CMAKE_BINARY_DIR}/homilia-ai"
        WORKING_DIRECTORY "${CMAKE_SOURCE_DIR}"
        BYPRODUCTS "${HELPER_OUTPUT}" "${CMAKE_BINARY_DIR}/homilia-ai"
        DEPENDS homilia_cargo
        USES_TERMINAL
        COMMENT "Building the transcription helper"
    )
    install(PROGRAMS "${CMAKE_BINARY_DIR}/homilia-ai" DESTINATION ${CMAKE_INSTALL_LIBDIR}/homilia)
endif()
add_library(homilia_core STATIC IMPORTED)
set_target_properties(homilia_core PROPERTIES IMPORTED_LOCATION "${CARGO_OUTPUT}")
# The engine brings its own OpenSSL. Its symbols stay inside, Qt loads the one of the system.
target_link_options(homilia_core INTERFACE "LINKER:--exclude-libs,ALL")
target_link_libraries(homilia_core INTERFACE PkgConfig::NATIVE stdc++ gcc_s util rt pthread m dl)

set_source_files_properties(qml/Theme.qml qml/Ui.qml PROPERTIES QT_QML_SINGLETON_TYPE TRUE)
file(GLOB HOMILIA_QML RELATIVE ${CMAKE_CURRENT_SOURCE_DIR} CONFIGURE_DEPENDS qml/*.qml)
file(GLOB HOMILIA_RESOURCES RELATIVE ${CMAKE_CURRENT_SOURCE_DIR} CONFIGURE_DEPENDS icons/*.svg icons/app/*.svg sounds/*.wav)

qt_add_library(homilia_ui STATIC)
qt_add_qml_module(homilia_ui
    URI Homilia
    RESOURCE_PREFIX /qt/qml
    IMPORTS QtMultimedia
    DEPENDENCIES QtQuick
    QML_FILES ${HOMILIA_QML}
    RESOURCES ${HOMILIA_RESOURCES}
    SOURCES
        app/core/core.cpp app/core/core.h
        app/core/emojimodel.cpp app/core/emojimodel.h
        app/core/homilia_core.h
        app/core/rowmodel.cpp app/core/rowmodel.h
        app/desktop/composerformat.cpp app/desktop/composerformat.h
        app/desktop/desktop.cpp app/desktop/desktop.h
        app/pictures/animatedpicture.cpp app/pictures/animatedpicture.h
        app/pictures/callvideo.cpp app/pictures/callvideo.h
        app/pictures/personpicture.cpp app/pictures/personpicture.h
        app/pictures/pictureprovider.cpp app/pictures/pictureprovider.h
        app/timeline/livetimeline.cpp app/timeline/livetimeline.h
        app/timeline/message.h
        app/timeline/messagedata.cpp app/timeline/messagedata.h
        app/timeline/messagetext.cpp app/timeline/messagetext.h
        app/timeline/rowheights.cpp app/timeline/rowheights.h
        app/timeline/timelinesource.h
        app/timeline/timelineview.cpp app/timeline/timelineview.h
        app/timeline/waveform.cpp app/timeline/waveform.h
)
target_include_directories(homilia_ui PUBLIC app app/core app/desktop app/pictures app/timeline)
target_link_libraries(homilia_ui PUBLIC
    Qt6::Core Qt6::Gui Qt6::Widgets Qt6::Quick Qt6::QuickControls2 Qt6::Svg Qt6::Multimedia
    KF6::Notifications KF6::StatusNotifierItem KF6::WindowSystem KF6::SonnetCore
    homilia_core
)
target_precompile_headers(homilia_ui PRIVATE <QtCore/QtCore> <QtQml/QtQml>)
add_dependencies(homilia_ui homilia_cargo)

qt_add_executable(homilia
    app/main.cpp
    app/demo/demoimages.cpp app/demo/demoimages.h
)
target_link_libraries(homilia PRIVATE homilia_ui homilia_uiplugin KF6::DBusAddons)

if(HOMILIA_DEVELOPMENT)
    find_package(Qt6 REQUIRED COMPONENTS Test)
    target_sources(homilia PRIVATE app/demo/hand.cpp app/demo/hand.h)
    target_compile_definitions(homilia PRIVATE HOMILIA_DEVELOPMENT)
    target_link_libraries(homilia PRIVATE Qt6::Test)
    qt_add_executable(homilia-benchmark
        app/demo/main.cpp
        app/demo/benchmark.cpp app/demo/benchmark.h
        app/demo/demochat.cpp app/demo/demochat.h
        app/demo/demoimages.cpp app/demo/demoimages.h
    )
    target_link_libraries(homilia-benchmark PRIVATE homilia_ui homilia_uiplugin)
endif()

install(TARGETS homilia RUNTIME DESTINATION ${CMAKE_INSTALL_BINDIR})
install(FILES packaging/net.devemperor.homilia.desktop DESTINATION ${CMAKE_INSTALL_DATADIR}/applications)
install(FILES packaging/net.devemperor.homilia.metainfo.xml DESTINATION ${CMAKE_INSTALL_DATADIR}/metainfo)
install(FILES packaging/homilia.notifyrc DESTINATION ${CMAKE_INSTALL_DATADIR}/knotifications6)
install(FILES icons/app/homilia.svg DESTINATION ${CMAKE_INSTALL_DATADIR}/icons/hicolor/scalable/apps RENAME net.devemperor.homilia.svg)
