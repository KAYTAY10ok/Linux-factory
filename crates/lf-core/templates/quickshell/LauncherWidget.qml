// Linux Factory — application launcher: a grid of shortcuts.
import QtQuick
import Quickshell
import Quickshell.Widgets

Card {
    id: root
    property var apps: []
    property int columns: 3
    property int iconSize: 44
    property bool labels: true

    Grid {
        id: grid
        anchors.centerIn: parent
        columns: Math.max(1, Math.min(root.columns, root.apps.length))
        readonly property real cellW: Math.min(root.iconSize * 1.9, root.innerWidth / Math.max(1, columns))
        rowSpacing: 8
        Repeater {
            model: root.apps
            delegate: Item {
                id: app
                required property var modelData
                width: grid.cellW
                height: root.iconSize + (root.labels ? root.px(-1) + 8 : 4)
                Rectangle {
                    anchors.fill: parent
                    anchors.margins: -2
                    radius: Math.max(6, root.cardRadius / 2)
                    color: Qt.rgba(root.accent.r, root.accent.g, root.accent.b, mouse.containsMouse ? 0.16 : 0)
                    Behavior on color { ColorAnimation { duration: 120 } }
                }
                IconImage {
                    anchors.horizontalCenter: parent.horizontalCenter
                    y: 2
                    implicitSize: root.iconSize
                    source: Quickshell.iconPath(app.modelData.icon, "application-x-executable")
                    scale: mouse.pressed ? 0.92 : mouse.containsMouse ? 1.08 : 1.0
                    Behavior on scale { NumberAnimation { duration: 140; easing.type: Easing.OutBack } }
                }
                Text {
                    visible: root.labels
                    anchors.bottom: parent.bottom
                    width: parent.width
                    horizontalAlignment: Text.AlignHCenter
                    elide: Text.ElideRight
                    text: app.modelData.name
                    color: root.fg
                    font.family: root.fontFamily
                    font.pixelSize: root.px(-1)
                }
                MouseArea {
                    id: mouse
                    anchors.fill: parent
                    hoverEnabled: true
                    cursorShape: Qt.PointingHandCursor
                    onClicked: Quickshell.execDetached(["sh", "-c", app.modelData.cmd])
                }
            }
        }
    }
}
