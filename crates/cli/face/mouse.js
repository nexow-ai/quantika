// What the mouse does to Kwami, the same for every avatar, as kwami.io's Interaction settings have
// it. quantika-cli passes the pane's mouse to the page and does what a click on the avatar asks
// itself, so only the user's own click opens the microphone.

const range = (key, label, min, max, step, value, set, more = {}) => ({ key, label, kind: 'range', min, max, step, value, set, ...more })
const toggle = (key, label, value, set, more = {}) => ({ key, label, kind: 'toggle', value, set, ...more })

const ACTIONS = [
  ['none', 'Nothing'], ['talk', 'Talk, as Alt+K'], ['think', 'Think'], ['pulse', 'Pulse'],
  ['random', 'Randomize'], ['avatar', 'Next avatar'], ['template', 'Next template']
]
const click = (key, label, value) => ({ key, label, kind: 'choice', options: ACTIONS, value, set: null, random: false })

const touch = (avatar, v) => {
  const blob = avatar.getBlob()
  if (!blob) return
  blob.setTouchStrength(v.touchStrength)
  blob.setTouchDuration(v.touchDuration)
  blob.setMaxTouchPoints(v.touchPoints)
  blob.setCursorFollowEnabled(v.cursorFollow)
  blob.setCursorFollowSensitivity(v.cursorSensitivity)
  // Its own double click would open the page's microphone: quantika-cli's does what's asked.
  blob.onDoubleClick = () => {}
}
const gaze = (avatar, v) => {
  const eye = avatar.getEyeIris()
  if (!eye) return
  eye.setFollowEnabled(v.eyeFollow)
  eye.setFollowSensitivity(v.eyeSensitivity)
  eye.setFollowPupilMotion(v.pupilMotion)
  eye.setFollowPupilMotionStrength(v.pupilStrength)
}

export const MOUSE = [
  { title: 'Clicks on it', fields: [
    click('clickLeft', 'Click', 'none'),
    click('clickDouble', 'Double click', 'talk'),
    click('clickRight', 'Right click', 'pulse'),
    click('clickDoubleRight', 'Double right click', 'random'),
    toggle('drag', 'Drag turns it', true, null, { random: false })
  ] },
  { title: 'Touch ripples', fields: [
    range('touchStrength', 'Strength', 0.1, 3, 0.05, 1, touch),
    range('touchDuration', 'Lasts', 100, 3000, 50, 1100, touch, { unit: ' ms' }),
    range('touchPoints', 'At once', 1, 20, 1, 5, touch)
  ] },
  { title: 'Following the pointer', fields: [
    toggle('cursorFollow', 'The blob leans to it', true, touch),
    range('cursorSensitivity', 'How much', 0.1, 2.5, 0.05, 1, touch),
    toggle('eyeFollow', 'The eye looks at it', true, gaze),
    range('eyeSensitivity', 'How much', 0.2, 2, 0.05, 1, gaze),
    toggle('pupilMotion', 'Its pupil moves', true, gaze),
    range('pupilStrength', 'How far', 0, 0.3, 0.01, 0.12, gaze)
  ] }
]
