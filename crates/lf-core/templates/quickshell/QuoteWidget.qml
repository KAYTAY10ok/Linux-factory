// Linux Factory — quote widget; more quotes take turns.
import QtQuick

Card {
    id: root
    property string text: ""
    property string author: ""
    property string more: ""
    property int everyMin: 60
    property string align: "left"
    property bool vertical: false
    readonly property int hAlign: align === "center" ? Text.AlignHCenter : align === "right" ? Text.AlignRight : Text.AlignLeft

    // Every quote: { text, author }. "text — author" lines in `more`.
    readonly property var quotes: {
        const out = root.text !== "" ? [{ text: root.text, author: root.author }] : [];
        for (const line of root.more.split("\n")) {
            const l = line.trim();
            if (l === "") continue;
            const cut = l.lastIndexOf(" — ");
            out.push(cut > 0 ? { text: l.slice(0, cut).trim(), author: l.slice(cut + 3).trim() } : { text: l, author: "" });
        }
        return out;
    }
    property int index: 0
    readonly property var quote: quotes.length > 0 ? quotes[index % quotes.length] : { text: "", author: "" }
    Timer {
        interval: Math.max(1, root.everyMin) * 60000
        repeat: true
        running: root.quotes.length > 1
        onTriggered: fade.restart()
    }
    SequentialAnimation {
        id: fade
        NumberAnimation { target: body; property: "opacity"; to: 0; duration: 400 }
        ScriptAction { script: root.index = (root.index + 1) % Math.max(1, root.quotes.length) }
        NumberAnimation { target: body; property: "opacity"; to: 1; duration: 400 }
    }

    Column {
        id: body
        anchors.verticalCenter: root.vertical ? undefined : parent.verticalCenter
        width: parent.width
        spacing: 8
        // Vertical: the quote's lines as columns, the author beside them.
        Row {
            visible: root.vertical
            x: root.align === "center" ? (parent.width - width) / 2 : root.align === "right" ? parent.width - width : 0
            spacing: Math.round(root.px(4) * 0.6)
            VerticalText {
                text: root.quote.text
                color: root.fg
                family: root.fontFamily
                pixelSize: root.px(4)
            }
            VerticalText {
                visible: root.quote.author !== ""
                text: root.quote.author
                color: root.accent
                family: root.fontFamily
                pixelSize: root.px(1)
            }
        }
        Text {
            visible: !root.vertical
            width: parent.width
            horizontalAlignment: root.hAlign
            wrapMode: Text.WordWrap
            text: "“" + root.quote.text + "”"
            color: root.fg
            font.family: root.fontFamily
            font.italic: true
            font.pixelSize: root.px(4)
        }
        Text {
            visible: !root.vertical && root.quote.author !== ""
            width: parent.width
            horizontalAlignment: root.hAlign
            text: "— " + root.quote.author
            color: root.accent
            font.family: root.fontFamily
            font.pixelSize: root.px(1)
        }
    }
}
