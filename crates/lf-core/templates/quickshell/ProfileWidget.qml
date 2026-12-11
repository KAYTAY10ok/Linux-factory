// Linux Factory — profile: picture, name, a greeting, lock and power buttons.
import QtQuick
import Quickshell
import Quickshell.Io

Card {
    id: root
    property string avatar: ""
    property string name: ""
    property string subtitle: "greeting"
    property bool buttons: true
    property string fullName: ""
    property string host: ""
    property real upSeconds: 0

    SystemClock { id: clock; precision: SystemClock.Minutes }
    Process {
        id: proc
        command: ["sh", "-c", "getent passwd \"$USER\" | cut -d: -f5 | cut -d, -f1; cat /etc/hostname 2>/dev/null || uname -n; cut -d. -f1 /proc/uptime"]
        running: true
        stdout: StdioCollector {
            id: out
            onStreamFinished: {
                const l = out.text.split("\n");
                root.fullName = (l[0] || "").trim();
                root.host = (l[1] || "").trim();
                root.upSeconds = Number(l[2]) || 0;
            }
        }
    }
    Timer { interval: 60000; running: root.subtitle === "uptime"; repeat: true; onTriggered: proc.running = true }

    readonly property string shown: name !== "" ? name : fullName !== "" ? fullName : (Quickshell.env("USER") || "")
    readonly property string initials: shown.split(/\s+/).filter(w => w).slice(0, 2).map(w => w[0].toUpperCase()).join("")
    readonly property string line: {
        if (subtitle === "host") return root.host;
        if (subtitle === "uptime") {
            const h = Math.floor(root.upSeconds / 3600), m = Math.floor(root.upSeconds % 3600 / 60);
            return (Theme.lang === "fr" ? "Allumé depuis " : "Up for ") + (h > 0 ? h + " h " : "") + m + " min";
        }
        if (subtitle === "greeting") {
            const h = clock.date.getHours();
            if (Theme.lang === "fr") return h < 5 || h >= 18 ? "Bonsoir !" : "Bonjour !";
            return h < 5 || h >= 18 ? "Good evening!" : h < 12 ? "Good morning!" : "Good afternoon!";
        }
        return "";
    }

    Row {
        anchors.fill: parent
        spacing: Math.round(root.innerWidth * 0.05)
        Item {
            id: pic
            width: Math.min(root.innerHeight, root.innerWidth * 0.4)
            height: width
            anchors.verticalCenter: parent.verticalCenter
            Rectangle {
                anchors.fill: parent
                radius: width / 2
                gradient: Gradient {
                    GradientStop { position: 0; color: root.accent }
                    GradientStop { position: 1; color: Theme.accent2 }
                }
                visible: photo.status !== Image.Ready
                Text {
                    anchors.centerIn: parent
                    text: root.initials
                    color: Theme.bg
                    font.family: root.fontFamily
                    font.bold: true
                    font.pixelSize: Math.round(parent.height * 0.38)
                }
            }
            RoundedImage {
                id: photo
                anchors.fill: parent
                circle: true
                source: root.avatar === "" ? "" : "file://" + root.avatar
            }
        }
        Column {
            anchors.verticalCenter: parent.verticalCenter
            width: parent.width - pic.width - parent.spacing
            spacing: 4
            Text {
                width: parent.width
                elide: Text.ElideRight
                text: root.shown
                color: root.fg
                font.family: root.fontFamily
                font.bold: true
                font.pixelSize: root.px(5)
            }
            Text {
                visible: text !== ""
                width: parent.width
                elide: Text.ElideRight
                text: root.line
                color: root.muted
                font.family: root.fontFamily
                font.pixelSize: root.px(0)
            }
            Row {
                visible: root.buttons
                spacing: 8
                topPadding: 4
                Repeater {
                    model: [
                        { glyph: "", cmd: "loginctl lock-session" },
                        { glyph: "", cmd: Theme.powermenu }
                    ]
                    delegate: Rectangle {
                        id: btn
                        required property var modelData
                        width: root.px(10)
                        height: width
                        radius: width / 2
                        color: Qt.rgba(root.accent.r, root.accent.g, root.accent.b, mouse.containsMouse ? 0.3 : 0.14)
                        Text {
                            anchors.centerIn: parent
                            text: btn.modelData.glyph
                            color: root.accent
                            font.family: Theme.monoFont
                            font.pixelSize: root.px(1)
                        }
                        MouseArea {
                            id: mouse
                            anchors.fill: parent
                            hoverEnabled: true
                            cursorShape: Qt.PointingHandCursor
                            onClicked: Quickshell.execDetached(["sh", "-c", btn.modelData.cmd])
                        }
                    }
                }
            }
        }
    }
}
