// Linux Factory — application dock.
import QtQuick
import Quickshell
import Quickshell.Wayland
import Quickshell.Widgets

PanelWindow {
    id: dock
    property var modelScreen
    property string position: "bottom"
    property int iconSize: 44
    property var apps: []

    screen: modelScreen
    color: "transparent"
    WlrLayershell.namespace: "lf-dock"
    anchors {
        bottom: dock.position === "bottom"
        top: dock.position === "top"
        left: dock.position === "left"
        right: dock.position === "right"
    }
    readonly property bool vertical: position === "left" || position === "right"
    margins { bottom: 8; top: 8; left: 8; right: 8 }
    implicitWidth: vertical ? iconSize + 24 : list.implicitWidth + 28
    implicitHeight: vertical ? list.implicitHeight + 28 : iconSize + 24

    Rectangle {
        anchors.fill: parent
        radius: Theme.rounding + 6
        color: Qt.rgba(Theme.surface.r, Theme.surface.g, Theme.surface.b, Theme.glassOpacity)
        border.width: 1
        border.color: Qt.rgba(Theme.fg.r, Theme.fg.g, Theme.fg.b, 0.14)
    }

    Grid {
        id: list
        anchors.centerIn: parent
        columns: dock.vertical ? 1 : Math.max(1, dock.apps.length)
        spacing: 10
        Repeater {
            model: dock.apps
            delegate: Item {
                required property var modelData
                width: dock.iconSize
                height: dock.iconSize
                IconImage {
                    anchors.centerIn: parent
                    implicitSize: dock.iconSize
                    source: Quickshell.iconPath(modelData.icon, "application-x-executable")
                    scale: mouse.containsMouse ? 1.18 : 1.0
                    Behavior on scale { NumberAnimation { duration: 160; easing.type: Easing.OutBack } }
                }
                MouseArea {
                    id: mouse
                    anchors.fill: parent
                    hoverEnabled: true
                    onClicked: Quickshell.execDetached(["sh", "-c", modelData.cmd])
                }
            }
        }
    }
}
