// Linux Factory — music widget (any MPRIS player: Spotify, Firefox, mpv…).
import QtQuick
import Quickshell
import Quickshell.Services.Mpris

Card {
    id: root
    readonly property var player: Mpris.players.values.length > 0 ? Mpris.players.values[0] : null

    Row {
        anchors.fill: parent
        anchors.margins: 12
        spacing: 12

        Rectangle {
            id: cover
            width: parent.height
            height: parent.height
            radius: Math.max(4, Theme.rounding / 2)
            color: Theme.surface
            clip: true
            Image {
                anchors.fill: parent
                source: root.player ? root.player.trackArtUrl : ""
                fillMode: Image.PreserveAspectCrop
                visible: status === Image.Ready
            }
            Text {
                anchors.centerIn: parent
                visible: !root.player || !root.player.trackArtUrl
                text: "♪"
                color: Theme.accent
                font.pixelSize: Math.round(parent.height * 0.45)
            }
        }

        Column {
            width: parent.width - cover.width - parent.spacing
            anchors.verticalCenter: parent.verticalCenter
            spacing: 4
            Text {
                width: parent.width
                elide: Text.ElideRight
                text: root.player ? root.player.trackTitle : (Theme.lang === "fr" ? "Rien en lecture" : "Nothing playing")
                color: Theme.fg
                font.family: Theme.font
                font.bold: true
                font.pixelSize: Theme.fontSize + 3
            }
            Text {
                width: parent.width
                elide: Text.ElideRight
                text: root.player ? root.player.trackArtist : ""
                color: Theme.muted
                font.family: Theme.font
                font.pixelSize: Theme.fontSize + 1
            }
            Row {
                spacing: 18
                Repeater {
                    model: [
                        { glyph: "⏮", action: "previous" },
                        { glyph: root.player && root.player.isPlaying ? "⏸" : "▶", action: "toggle" },
                        { glyph: "⏭", action: "next" }
                    ]
                    delegate: Text {
                        required property var modelData
                        text: modelData.glyph
                        color: mouse.containsMouse ? Theme.accent : Theme.fg
                        font.pixelSize: Theme.fontSize + 6
                        MouseArea {
                            id: mouse
                            anchors.fill: parent
                            hoverEnabled: true
                            onClicked: {
                                if (!root.player) return;
                                if (modelData.action === "previous") root.player.previous();
                                else if (modelData.action === "next") root.player.next();
                                else root.player.togglePlaying();
                            }
                        }
                    }
                }
            }
        }
    }
}
