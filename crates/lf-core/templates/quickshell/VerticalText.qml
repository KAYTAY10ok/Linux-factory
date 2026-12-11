// Linux Factory — vertical writing: letters top to bottom, a column per line,
// columns from left to right.
import QtQuick

Row {
    id: vt
    property string text: ""
    property color color: Theme.fg
    property string family: Theme.font
    property int pixelSize: 14
    property bool bold: false
    property bool italic: false
    spacing: Math.round(pixelSize * 0.4)

    Repeater {
        model: vt.text === "" ? [] : vt.text.split("\n")
        delegate: Text {
            required property var modelData
            // One letter per line; Array.from keeps surrogate pairs whole.
            text: Array.from(modelData.trim()).join("\n")
            color: vt.color
            font.family: vt.family
            font.pixelSize: vt.pixelSize
            font.bold: vt.bold
            font.italic: vt.italic
            horizontalAlignment: Text.AlignHCenter
            // Every letter the same height, whatever the font's line spacing.
            lineHeightMode: Text.FixedHeight
            lineHeight: Math.ceil(vt.pixelSize * 1.15)
        }
    }
}
