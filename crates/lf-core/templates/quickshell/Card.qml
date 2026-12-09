// Linux Factory — widget background (glass, solid or transparent).
import QtQuick

Rectangle {
    id: card
    property string variant: "glass"
    radius: Theme.rounding
    clip: true
    color: variant === "transparent" ? "transparent"
         : variant === "solid" ? Theme.surface
         : Qt.rgba(Theme.surface.r, Theme.surface.g, Theme.surface.b, Theme.glassOpacity)
    border.width: variant === "transparent" ? 0 : 1
    border.color: Qt.rgba(Theme.fg.r, Theme.fg.g, Theme.fg.b, 0.14)
}
