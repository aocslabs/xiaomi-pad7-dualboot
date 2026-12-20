// On-screen keyboard for the Pad 7, kept apart from the bar so it works next to
// Serpantinum and the built-in panel alike. Run as `qs -c uke-keyboard`.
// Toggle: the round button on the right edge, or `qs -c uke-keyboard ipc call keyboard toggle`.
import QtQuick
import QtQuick.Layouts
import Quickshell
import Quickshell.Io
import Quickshell.Wayland

ShellRoot {
    id: root
    property bool open: false
    readonly property color bg: "#e6141a22"
    readonly property color tile: "#263241"
    readonly property color accent: "#7fc8ff"
    readonly property color fg: "#eef3f8"

    function run(args) { Quickshell.execDetached(args) }

    IpcHandler {
        target: "keyboard"
        function toggle(): void { root.open = !root.open }
        function open(): void { root.open = true }
        function close(): void { root.open = false }
    }

    component Label: Text { color: root.fg; font.pixelSize: 15; font.family: "Noto Sans" }

    // 44 px is the smallest comfortable finger target.
    component Btn: Rectangle {
        id: btn
        property string label
        property bool on: false
        signal tapped
        implicitWidth: Math.max(44, t.implicitWidth + 24)
        implicitHeight: 44
        radius: 12
        color: m.pressed ? root.accent : on ? "#3a5f7d" : root.tile
        Accessible.role: Accessible.Button
        Accessible.name: label
        Label { id: t; anchors.centerIn: parent; text: btn.label; color: m.pressed ? "#10151b" : root.fg }
        MouseArea { id: m; anchors.fill: parent; onClicked: btn.tapped() }
    }

    // Small handle on the right edge, clear of a bottom dock and a top bar.
    PanelWindow {
        visible: !root.open
        anchors { right: true }
        margins { right: 4 }
        exclusionMode: ExclusionMode.Ignore
        implicitWidth: 44
        implicitHeight: 44
        color: "transparent"
        WlrLayershell.namespace: "uke-keyboard-handle"
        WlrLayershell.keyboardFocus: WlrKeyboardFocus.None
        Btn { anchors.fill: parent; radius: 22; opacity: 0.8; label: "Aa"; onTapped: root.open = true }
    }

    // Never takes focus, so wtype's virtual keyboard reaches the active window.
    // ponytail: one wtype process per tap; a persistent virtual-keyboard client if typing lags.
    LazyLoader {
        active: root.open
        PanelWindow {
            id: kb
            property bool shift: false
            property bool ctrl: false
            property bool symbols: false
            readonly property var letters: ["qwertyuiop", "asdfghjkl", "zxcvbnm"]
            readonly property var signs: ["1234567890", "@#$%&-+()", "*\"':;!?"]
            function key(name) { root.run(["wtype"].concat(ctrl ? ["-M", "ctrl"] : [], ["-k", name], ctrl ? ["-m", "ctrl"] : [])); shift = ctrl = false }
            function type(c) {
                if (ctrl) return key(c)
                root.run(["wtype", "--", shift ? c.toUpperCase() : c]); shift = false
            }
            anchors { bottom: true; left: true; right: true }
            implicitHeight: 300
            color: root.bg
            WlrLayershell.namespace: "uke-keyboard"
            WlrLayershell.layer: WlrLayer.Overlay
            WlrLayershell.keyboardFocus: WlrKeyboardFocus.None
            component Key: Btn { Layout.fillWidth: true; Layout.fillHeight: true; Layout.preferredWidth: 10 }
            ColumnLayout {
                anchors { fill: parent; margins: 6 }
                spacing: 6
                Repeater {
                    model: kb.symbols ? kb.signs : kb.letters
                    RowLayout {
                        id: row
                        required property string modelData
                        required property int index
                        spacing: 6
                        Key { visible: row.index === 2; Layout.preferredWidth: 15; label: "Shift"; on: kb.shift; onTapped: kb.shift = !kb.shift }
                        Repeater {
                            model: row.modelData.split("")
                            Key { required property string modelData; label: kb.shift ? modelData.toUpperCase() : modelData; onTapped: kb.type(modelData) }
                        }
                        Key { visible: row.index === 2; Layout.preferredWidth: 15; label: "Hapus"; onTapped: kb.key("BackSpace") }
                    }
                }
                RowLayout {
                    spacing: 6
                    Key { Layout.preferredWidth: 14; label: kb.symbols ? "abc" : "?123"; on: kb.symbols; onTapped: kb.symbols = !kb.symbols }
                    Key { label: "Ctrl"; on: kb.ctrl; onTapped: kb.ctrl = !kb.ctrl }
                    Key { label: "Esc"; onTapped: kb.key("Escape") }
                    Key { label: "Tab"; onTapped: kb.key("Tab") }
                    Key { label: "/"; onTapped: kb.type("/") }
                    Key { Layout.preferredWidth: 36; label: "Spasi"; onTapped: kb.key("space") }
                    Key { label: "."; onTapped: kb.type(".") }
                    Key { label: "←"; onTapped: kb.key("Left") }
                    Key { label: "→"; onTapped: kb.key("Right") }
                    Key { Layout.preferredWidth: 16; label: "Enter"; onTapped: kb.key("Return") }
                    Key { label: "⌄"; onTapped: root.open = false }
                }
            }
        }
    }
}
