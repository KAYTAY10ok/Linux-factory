// Linux Factory — a widget's card: glass, solid or transparent, with its own
// corner radius, opacity, accent color, padding, text size, font, text color,
// border, shadow and texture.
// The widget's content goes inside the padding.
import QtQuick
import QtQuick.Effects

Item {
    id: card
    default property alias content: inner.data
    property string variant: "glass"
    property int cardRadius: Theme.rounding
    property real cardOpacity: Theme.glassOpacity
    property color accent: Theme.accent
    property int padding: 14
    property real textScale: 1
    property string fontFamily: Theme.font
    property color fg: Theme.fg
    // Secondary text: the theme's, or the chosen text color, dimmed.
    readonly property color muted: Qt.colorEqual(fg, Theme.fg) ? Theme.muted : Qt.rgba(fg.r, fg.g, fg.b, 0.62)
    property bool showBorder: true
    property bool shadow: false
    property string texture: "none"
    property real textureStrength: 0.35
    // Room left around the card for its shadow, inside the widget's window.
    readonly property int inset: shadow && variant !== "transparent" ? 16 : 0
    readonly property real innerWidth: inner.width
    readonly property real innerHeight: inner.height
    // Text sizes, following the theme's font size and this widget's scale.
    function px(base) {
        return Math.max(6, Math.round((Theme.fontSize + base) * textScale));
    }

    Rectangle {
        id: bg
        anchors.fill: parent
        anchors.margins: card.inset
        radius: card.cardRadius
        color: card.variant === "transparent" ? "transparent"
             : card.variant === "solid" ? Theme.surface
             : Qt.rgba(Theme.surface.r, Theme.surface.g, Theme.surface.b, card.cardOpacity)
        border.width: card.variant === "transparent" || !card.showBorder ? 0 : 1
        border.color: Qt.rgba(Theme.fg.r, Theme.fg.g, Theme.fg.b, 0.14)
        layer.enabled: card.inset > 0
        layer.effect: MultiEffect {
            shadowEnabled: true
            shadowColor: "#a0000000"
            shadowBlur: 0.9
            shadowVerticalOffset: 5
            shadowHorizontalOffset: 0
        }
    }
    Texture {
        anchors.fill: bg
        name: card.variant === "transparent" ? "none" : card.texture
        strength: card.textureStrength
        tint: card.fg
        radius: card.cardRadius
    }
    Item {
        id: inner
        anchors.fill: bg
        anchors.margins: card.padding
    }
}
