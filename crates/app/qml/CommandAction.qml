import QtQuick.Controls as QQC2

// An action that the command palette lists too: the menus, the buttons and the palette run the
// same action, so no logic is written twice.
QQC2.Action {
    /// Id the palette hands back.
    property string cmd: ""
    /// Heading in the palette: the suffix of the key `palette.group.<group>`.
    property string group: ""
    /// Names a shortcut as the keyboard of the language does; the host's `keyName`.
    property var keyName: sequence => sequence
    /// The key as the palette shows it ("Strg+K"): the shortcut, named. Set it only where the
    /// key acts elsewhere (Space / K, the arrows); empty for none.
    property string keys: shortcut ? keyName(String(shortcut)) : ""
}
