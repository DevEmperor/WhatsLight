cmake_minimum_required(VERSION 3.25)
file(STRINGS VERSION HOMILIA_VERSION LIMIT_COUNT 1)
set_property(DIRECTORY APPEND PROPERTY CMAKE_CONFIGURE_DEPENDS VERSION)
project(homilia VERSION ${HOMILIA_VERSION} LANGUAGES CXX)

set(CMAKE_CXX_STANDARD 23)
set(CMAKE_CXX_STANDARD_REQUIRED ON)
if(NOT CMAKE_BUILD_TYPE)
    set(CMAKE_BUILD_TYPE RelWithDebInfo)
endif()

find_package(Qt6 6.8 REQUIRED COMPONENTS Core Gui Quick QuickControls2 Svg)
qt_standard_project_setup(REQUIRES 6.8)
qt_policy(SET QTP0004 NEW)

add_compile_options(-Wall -Wextra)
add_compile_definitions(QT_NO_CAST_TO_ASCII QT_NO_KEYWORDS HOMILIA_VERSION="${HOMILIA_VERSION}")

set_source_files_properties(qml/Theme.qml PROPERTIES QT_QML_SINGLETON_TYPE TRUE)
file(GLOB HOMILIA_QML RELATIVE ${CMAKE_CURRENT_SOURCE_DIR} CONFIGURE_DEPENDS qml/*.qml)
file(GLOB HOMILIA_ICONS RELATIVE ${CMAKE_CURRENT_SOURCE_DIR} CONFIGURE_DEPENDS icons/*.svg)

qt_add_executable(homilia
    app/main.cpp
    app/demo/benchmark.cpp app/demo/benchmark.h
    app/demo/demoimages.cpp app/demo/demoimages.h
)
qt_add_qml_module(homilia
    URI Homilia
    QML_FILES ${HOMILIA_QML}
    RESOURCES ${HOMILIA_ICONS}
    SOURCES
        app/demo/demochat.cpp app/demo/demochat.h
        app/timeline/message.h
        app/timeline/messagedata.cpp app/timeline/messagedata.h
        app/timeline/messagetext.cpp app/timeline/messagetext.h
        app/timeline/rowheights.cpp app/timeline/rowheights.h
        app/timeline/timelinesource.h
        app/timeline/timelineview.cpp app/timeline/timelineview.h
        app/timeline/waveform.cpp app/timeline/waveform.h
)
target_include_directories(homilia PRIVATE app app/demo app/timeline)
target_link_libraries(homilia PRIVATE Qt6::Core Qt6::Gui Qt6::Quick Qt6::QuickControls2 Qt6::Svg)

install(TARGETS homilia)
