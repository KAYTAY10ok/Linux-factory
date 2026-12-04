// Linux Factory — Quickshell bar (menu-bar style).
import QtQuick
import Quickshell
import Quickshell.Wayland

PanelWindow {
    id: bar
    property var modelScreen
    property string position: "top"
    property string barStyle: "solid"
    property int barHeight: 28
    property int barMargin: 0
    property var leftModules: []
    property var centerModules: []
    property var rightModules: []

    screen: modelScreen
    color: "transparent"
    WlrLayershell.namespace: "lf-bar"
    anchors {
        top: bar.position === "top"
        bottom: bar.position === "bottom"
        left: true
        right: true
    }
    margins {
        top: bar.position === "top" ? bar.barMargin : 0
        bottom: bar.position === "bottom" ? bar.barMargin : 0
        left: bar.barStyle === "floating" ? Theme.gapsOut : 0
        right: bar.barStyle === "floating" ? Theme.gapsOut : 0
    }
    implicitHeight: bar.barHeight

    Rectangle {
        anchors.fill: parent
        radius: bar.barStyle === "floating" ? Theme.rounding : 0
        color: bar.barStyle === "solid" || bar.barStyle === "floating"
               ? Qt.rgba(Theme.bg.r, Theme.bg.g, Theme.bg.b, 0.72) : "transparent"
        border.width: bar.barStyle === "floating" ? 1 : 0
        border.color: Qt.rgba(Theme.fg.r, Theme.fg.g, Theme.fg.b, 0.12)
    }

    Row {
        anchors.left: parent.left
        anchors.leftMargin: 10
        anchors.verticalCenter: parent.verticalCenter
        spacing: 6
        Repeater { model: bar.leftModules; delegate: BarModule { required property var modelData; name: modelData; pill: bar.barStyle === "pills"; barHeight: bar.barHeight } }
    }
    Row {
        anchors.centerIn: parent
        spacing: 6
        Repeater { model: bar.centerModules; delegate: BarModule { required property var modelData; name: modelData; pill: bar.barStyle === "pills"; barHeight: bar.barHeight } }
    }
    Row {
        anchors.right: parent.right
        anchors.rightMargin: 10
        anchors.verticalCenter: parent.verticalCenter
        spacing: 6
        Repeater { model: bar.rightModules; delegate: BarModule { required property var modelData; name: modelData; pill: bar.barStyle === "pills"; barHeight: bar.barHeight } }
    }
}
