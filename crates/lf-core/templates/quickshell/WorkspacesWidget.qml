// Linux Factory — Hyprland workspaces: numbers, dots or pills.
import QtQuick
import Quickshell
import Quickshell.Hyprland

Card {
    id: root
    property string style: "numbers"
    property int count: 5
    property bool vertical: false

    readonly property int active: Hyprland.focusedMonitor && Hyprland.focusedMonitor.activeWorkspace ? Hyprland.focusedMonitor.activeWorkspace.id : 1
    function used(id) {
        return Hyprland.workspaces.values.some(w => w.id === id);
    }
    readonly property real cell: vertical ? Math.min(root.innerWidth, root.innerHeight / count * 0.8) : Math.min(root.innerHeight, root.innerWidth / count * 0.8)

    Grid {
        anchors.centerIn: parent
        columns: root.vertical ? 1 : root.count
        spacing: root.cell * 0.25
        Repeater {
            model: root.count
            delegate: Item {
                id: ws
                required property int index
                readonly property int wid: index + 1
                readonly property bool on: root.active === wid
                width: root.style === "pills" && on && !root.vertical ? root.cell * 2 : root.cell
                height: root.style === "pills" && on && root.vertical ? root.cell * 2 : root.cell
                Behavior on width { NumberAnimation { duration: 220; easing.type: Easing.OutCubic } }
                Behavior on height { NumberAnimation { duration: 220; easing.type: Easing.OutCubic } }
                Rectangle {
                    anchors.centerIn: parent
                    width: root.style === "dots" ? parent.width * (ws.on ? 0.6 : 0.4) : parent.width
                    height: root.style === "dots" ? width : parent.height
                    radius: root.style === "numbers" ? Math.max(4, root.cardRadius / 2) : height / 2
                    color: ws.on ? root.accent
                         : root.used(ws.wid) ? Qt.rgba(Theme.fg.r, Theme.fg.g, Theme.fg.b, 0.28)
                         : Qt.rgba(Theme.fg.r, Theme.fg.g, Theme.fg.b, root.style === "numbers" ? 0.08 : 0.14)
                    Behavior on color { ColorAnimation { duration: 180 } }
                    Behavior on width { NumberAnimation { duration: 220 } }
                }
                Text {
                    visible: root.style === "numbers"
                    anchors.centerIn: parent
                    text: ws.wid
                    color: ws.on ? Theme.bg : Theme.fg
                    font.family: Theme.font
                    font.bold: true
                    font.pixelSize: Math.round(root.cell * 0.42 * root.textScale)
                }
                MouseArea {
                    anchors.fill: parent
                    cursorShape: Qt.PointingHandCursor
                    onClicked: Quickshell.execDetached(["/usr/local/lib/linux-factory/hypr-do", "workspace", String(ws.wid)])
                }
            }
        }
    }
}
