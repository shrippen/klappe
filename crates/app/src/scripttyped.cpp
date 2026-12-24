#include "scripttyped.h"

#include <QtGui/QInputMethodEvent>
#include <QtGui/QKeyEvent>

namespace klappe {

namespace {

// `text` when it is one character to see (a space counts), else nothing: control characters
// (Enter, Ctrl+V) and whole words of an input method are no typing to correct.
QString single(const QString& text)
{
    const auto points = text.toUcs4();

    return points.size() == 1 && QChar::isPrint(points.first()) ? text : QString();
}

}

ScriptTyped::ScriptTyped(QObject* parent)
    : QObject(parent)
{
}

QObject* ScriptTyped::target() const
{
    return m_target;
}

void ScriptTyped::setTarget(QObject* target)
{
    if (target == m_target) {
        return;
    }
    if (m_target) {
        m_target->removeEventFilter(this);
    }
    m_target = target;
    m_typed.clear();
    if (m_target) {
        m_target->installEventFilter(this);
    }
    Q_EMIT targetChanged();
}

QString ScriptTyped::take()
{
    return std::exchange(m_typed, QString());
}

bool ScriptTyped::eventFilter(QObject* watched, QEvent* event)
{
    switch (event->type()) {
    case QEvent::KeyPress:
        m_typed = single(static_cast<QKeyEvent*>(event)->text());
        break;
    case QEvent::InputMethod: {
        // While composing there is no commit: nothing is corrected before it stands.
        const auto* input = static_cast<QInputMethodEvent*>(event);
        m_typed = single(input->commitString());
        break;
    }
    // A click of the middle button pastes without a key.
    case QEvent::MouseButtonPress:
        m_typed.clear();
        break;
    default:
        break;
    }

    return QObject::eventFilter(watched, event);
}

}
