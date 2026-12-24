// The WhatsApp pane's bridge. It links Quantika as a device of the user's WhatsApp, by the QR
// code the pane shows, and keeps their chats, with Baileys. quantika-cli writes it to its folder,
// ~/.config/quantika/whatsapp, which only the user opens, and runs it there. It reads what the
// pane asks, a JSON object a line, and says what to show the same way:
//
//   to the pane    {"status": text}  {"qr": text}  {"me": name}  {"chats": [chat, …]}
//                  {"chat": id, "messages": [message, …]}  {"error": text}  {"stopped": why}
//                  {"notify": {"chat": id, "name": name, "text": text}}
//                  {"view": file, "id": message id, "media": what it is}
//   from the pane  {"open": id or null}  {"send": id, "text": text, "file": path or null}
//                  {"read": id}  {"fetch": message id, "view": true to see it, else only if small}
//                  {"logout": true}
//
// It ends when the pane closes its input, and after saying it stopped.

import { execFile, execFileSync } from 'node:child_process'
import fs from 'node:fs'
import path from 'node:path'
import readline from 'node:readline'

const BAILEYS = '7.2.4'
/** The messages kept of each chat, the last ones. */
const KEPT = 300
/** The chats the pane is told of, the latest. */
const LISTED = 500
const STORE = 'store.json'
const LOCK = 'bridge.pid'
/** The largest video fetched unasked, for a still of it. */
const SMALL = 16_000_000

process.umask(0o077)
const say = what => process.stdout.write(`${JSON.stringify(what)}\n`)
process.on('unhandledRejection', err => console.error(err?.stack ?? String(err)))

/** The chat open in the pane. */
let open = null
const fresh = () => ({ chats: {}, names: {}, pn: {} })
let store = fresh()
try {
  store = { ...store, ...JSON.parse(fs.readFileSync(STORE, 'utf8')) }
} catch {}
let dirty = false
const save = () => {
  if (!dirty) return
  dirty = false
  fs.writeFileSync(`${STORE}.tmp`, JSON.stringify(store))
  fs.renameSync(`${STORE}.tmp`, STORE)
}
let locked = false
const quit = () => {
  save()
  if (locked) fs.rmSync(LOCK, { force: true })
  process.exit(0)
}
const stop = why => {
  say({ stopped: why })
  quit()
}

if (Number(process.versions.node.split('.')[0]) < 20) {
  stop(`WhatsApp needs Node.js 20 or newer, and this one is ${process.versions.node}.`)
}

// One bridge a link: two would each take the other's place with WhatsApp.
// ponytail: a pid file; a pid reused by another program reads as a bridge until it ends.
const running = pid => {
  try {
    return process.kill(pid, 0)
  } catch (err) {
    return err.code === 'EPERM'
  }
}
let other = 0
try {
  other = Number(fs.readFileSync(LOCK, 'utf8'))
} catch {}
if (other && other !== process.pid && running(other)) {
  stop('WhatsApp is open in another Quantika pane. Close it there, then press Enter here.')
}
fs.writeFileSync(LOCK, String(process.pid))
locked = true

const installed = () => {
  try {
    return JSON.parse(fs.readFileSync('node_modules/baileys/package.json', 'utf8')).version === BAILEYS
  } catch {
    return false
  }
}
if (!installed()) {
  say({ status: `Installing Baileys ${BAILEYS}, the library that speaks to WhatsApp, once…` })
  fs.writeFileSync('package.json', JSON.stringify({ private: true, dependencies: { baileys: BAILEYS } }))
  // The npm beside this node, as the desktop's PATH may lack it.
  const npm = path.join(path.dirname(process.execPath), 'npm')
  const args = ['install', '--omit=dev', '--ignore-scripts', '--no-audit', '--no-fund', '--loglevel=error']
  try {
    execFileSync(fs.existsSync(npm) ? npm : 'npm', args, { stdio: ['ignore', 'ignore', 'inherit'] })
  } catch (err) {
    stop(`npm couldn't install Baileys: ${err.message}`)
  }
}
const {
  default: makeWASocket,
  DisconnectReason,
  defaultReconnectPolicy,
  downloadMediaMessage,
  fetchLatestBaileysVersion,
  getContentType,
  isJidGroup,
  jidNormalizedUser,
  normalizeMessageContent,
  proto,
  useMultiFileAuthState,
} = await import('baileys')

// Long, from protobuf, or a number.
const numeric = long => Number(long?.toString() ?? 0) || 0
const canonical = jid => {
  const id = jidNormalizedUser(jid)
  return store.pn[id] ?? id
}
const thread = id => (store.chats[id] ??= { id, name: '', time: 0, unread: 0, messages: [] })
const find = (chat, id) => store.chats[chat]?.messages.findLast(message => message.id === id)

/** Learns that `lid` is `pn`'s, and puts a chat kept by the one into the other's. */
const map = ({ lid, pn }) => {
  if (!lid?.endsWith('@lid') || !pn?.endsWith('@s.whatsapp.net')) return
  ;[lid, pn] = [jidNormalizedUser(lid), jidNormalizedUser(pn)]
  store.pn[lid] = pn
  const old = store.chats[lid]
  if (!old) return
  delete store.chats[lid]
  const into = thread(pn)
  const seen = new Set(into.messages.map(message => message.id))
  into.messages = [...into.messages, ...old.messages.filter(message => !seen.has(message.id))]
    .sort((a, b) => a.time - b.time)
    .slice(-KEPT)
  into.name ||= old.name
  into.time = Math.max(into.time, old.time)
  into.unread += old.unread
  if (open === lid) open = pn
}
const alternative = (jid, alt) => jid && alt && map(jid.endsWith('@lid') ? { lid: jid, pn: alt } : { lid: alt, pn: jid })

const contact = person => {
  alternative(person.lid, person.phoneNumber)
  const name = person.name || person.verifiedName || person.notify
  if (!name) return
  for (const id of [person.id, person.lid, person.phoneNumber].filter(Boolean)) {
    // A name the user saved over the one they gave themselves.
    if (person.name || !store.names[canonical(id)]) store.names[canonical(id)] = name
  }
}

/** A chat as WhatsApp says it; an update's unread count over zero is how many more. */
const chat = (said, update) => {
  if (!said.id || ignored(said.id)) return
  const kept = thread(canonical(said.id))
  if (said.name) kept.name = said.name
  const unread = said.unreadCount
  // Under zero: marked unread.
  if (typeof unread === 'number') {
    kept.unread = unread < 0 ? Math.max(kept.unread, 1) : update && unread > 0 ? kept.unread + unread : unread
  }
  kept.time = Math.max(kept.time, numeric(said.conversationTimestamp ?? said.lastMessageRecvTimestamp))
  // Under zero: muted for good.
  if ('muteEndTime' in said) kept.muted = numeric(said.muteEndTime) < 0 ? Number.MAX_SAFE_INTEGER : numeric(said.muteEndTime)
}

const labelled = (what, caption) => (caption ? `[${what}] ${caption}` : `[${what}]`)
const duration = time => (time ? ` ${Math.floor(time / 60)}:${String(time % 60).padStart(2, '0')}` : '')
const size = bytes => (bytes >= 1e6 ? `${(bytes / 1e6).toFixed(1)} MB` : `${Math.max(1, Math.round(bytes / 1e3))} KB`)
/** What a message says, or undefined for one that says nothing to show. */
const textOf = content => {
  const type = getContentType(content)
  const message = type && content[type]
  switch (type) {
    case 'conversation':
      return message
    case 'extendedTextMessage':
      return message.text
    case 'imageMessage':
      return labelled('Photo', message.caption)
    case 'videoMessage':
      return labelled(`${message.gifPlayback ? 'GIF' : 'Video'}${duration(message.seconds)}`, message.caption)
    case 'ptvMessage':
      return `[Video message${duration(message.seconds)}]`
    case 'audioMessage':
      return `[${message.ptt ? 'Voice message' : 'Audio'}${duration(message.seconds)}]`
    case 'documentMessage': {
      const pages = message.pageCount > 1 ? `${message.pageCount} pages` : ''
      const bytes = numeric(message.fileLength) && size(numeric(message.fileLength))
      return labelled([`Document ${message.fileName ?? ''}`.trim(), pages, bytes].filter(Boolean).join(' · '), message.caption)
    }
    case 'stickerMessage':
      return '[Sticker]'
    case 'contactMessage':
      return `[Contact] ${message.displayName ?? ''}`
    case 'contactsArrayMessage':
      return '[Contacts]'
    case 'locationMessage':
    case 'liveLocationMessage':
      return '[Location]'
    case 'pollCreationMessage':
    case 'pollCreationMessageV2':
    case 'pollCreationMessageV3':
      return `[Poll] ${message.name ?? ''}`
    case 'eventMessage':
      return `[Event] ${message.name ?? ''}`
    default:
      return undefined
  }
}

const ignored = jid => jid.endsWith('@broadcast') || jid.endsWith('@newsletter')

/** Messages with a file, by what the pane calls it. */
const MEDIA = {
  imageMessage: 'image',
  stickerMessage: 'sticker',
  videoMessage: 'video',
  ptvMessage: 'video',
  audioMessage: 'audio',
  documentMessage: 'document',
}
fs.mkdirSync('media', { recursive: true })
const named = id => id.replace(/[^\w-]/g, '')
/** What fetching a message's file needs, how a voice message rises and falls, and the small
 * picture WhatsApp sends with a photo, a video or a document, kept as a file beside theirs. */
const media = (type, content, id) => {
  const said = content[type]
  // Stored as a video, which is what a video message is.
  const as = type === 'ptvMessage' ? 'videoMessage' : type
  const { url, directPath, mediaKey, fileEncSha256, fileSha256, fileLength, mimetype, fileName } = said
  const raw = proto.Message.encode({ [as]: { url, directPath, mediaKey, fileEncSha256, fileSha256, fileLength, mimetype } }).finish()
  const kept = { kind: MEDIA[type], mimetype: mimetype ?? '', name: fileName ?? '', raw: Buffer.from(raw).toString('base64') }
  if (said.waveform?.length) kept.wave = Buffer.from(said.waveform).toString('base64')
  const thumb = said.jpegThumbnail?.length ? said.jpegThumbnail : said.pngThumbnail
  if (thumb?.length) {
    kept.thumb = path.resolve('media', `${named(id)}.thumb`)
    if (!fs.existsSync(kept.thumb)) fs.writeFileSync(kept.thumb, thumb)
  }
  return kept
}

/** A reaction to `target`, or one taken back. */
const react = (target, { key, text }) => {
  const who = key?.fromMe ? 'me' : canonical(key?.participant || key?.remoteJid || '')
  target.reactions ??= {}
  if (text) target.reactions[who] = text
  else delete target.reactions[who]
}

const add = said => {
  const key = said.key ?? {}
  if (!key.remoteJid || !key.id || ignored(key.remoteJid)) return
  alternative(key.remoteJid, key.remoteJidAlt)
  alternative(key.participant, key.participantAlt)
  const id = canonical(key.remoteJid)
  const sender = key.fromMe ? '' : canonical(key.participant || key.remoteJid)
  if (sender && said.pushName && !store.names[sender]) store.names[sender] = said.pushName
  const content = normalizeMessageContent(said.message)
  const type = getContentType(content)
  // Reactions come as messages.reaction, or with what they're to, as the history has them.
  if (type === 'protocolMessage') {
    const { key: of, type: kind, editedMessage } = content.protocolMessage
    const target = of?.id && find(id, of.id)
    if (target && kind === 0) target.text = 'This message was deleted.'
    if (target && editedMessage) {
      target.text = textOf(normalizeMessageContent(editedMessage)) ?? target.text
      target.edited = true
    }
    return
  }
  const text = textOf(content)
  const kept = thread(id)
  const known = find(id, key.id)
  if (known) {
    known.status = Math.max(known.status, said.status ?? 0)
    said.reactions?.forEach(reaction => react(known, reaction))
    return
  }
  if (text === undefined) return
  const time = numeric(said.messageTimestamp)
  // Mine from the history say no status once WhatsApp has them.
  const status = said.status ?? (key.fromMe ? 2 : 0)
  const message = { id: key.id, me: !!key.fromMe, from: sender, text, time, status }
  // What read receipts and fetching its file name.
  message.key = { remoteJid: key.remoteJid, id: key.id, participant: key.participant, fromMe: !!key.fromMe }
  if (MEDIA[type]) message.media = media(type, content, key.id)
  said.reactions?.forEach(reaction => react(message, reaction))
  kept.messages.push(message)
  // The history comes newest first, in pieces.
  if (kept.messages.length > 1 && kept.messages.at(-2).time > time) kept.messages.sort((a, b) => a.time - b.time)
  if (kept.messages.length > KEPT) kept.messages.splice(0, kept.messages.length - KEPT)
  kept.time = Math.max(kept.time, time)
}

// Times as the user's clock and language say.
const midnight = () => new Date().setHours(0, 0, 0, 0) / 1000
const clock = time => new Date(time * 1000).toLocaleTimeString([], { hour: '2-digit', minute: '2-digit' })
const day = time => {
  const today = midnight()
  if (time >= today) return 'Today'
  if (time >= today - 86400) return 'Yesterday'
  const week = time >= today - 6 * 86400
  const shown = week ? { weekday: 'long' } : { weekday: 'short', day: 'numeric', month: 'short', year: 'numeric' }
  return new Date(time * 1000).toLocaleDateString([], shown)
}
const when = time => {
  if (!time) return ''
  if (time >= midnight() - 6 * 86400) return time >= midnight() ? clock(time) : day(time)
  return new Date(time * 1000).toLocaleDateString([], { day: 'numeric', month: 'numeric', year: '2-digit' })
}

const number = id => id.split('@')[0]
const nameOf = id => store.names[id] || (id.endsWith('@s.whatsapp.net') ? `+${number(id)}` : number(id))
const title = kept => kept.name || nameOf(kept.id)

let timer = null
const changed = () => {
  dirty = true
  timer ??= setTimeout(tell, 150)
}
const tell = () => {
  timer = null
  const chats = Object.values(store.chats)
    .filter(kept => kept.messages.length || kept.name)
    .sort((a, b) => b.time - a.time)
    .slice(0, LISTED)
  say({
    chats: chats.map(kept => {
      const group = !!isJidGroup(kept.id)
      const last = kept.messages.at(-1)
      const who = !last ? '' : last.me ? 'You: ' : group ? `${nameOf(last.from)}: ` : ''
      const { id, time, unread } = kept
      return { id, name: title(kept), last: last ? who + last.text : '', when: when(time), unread, group }
    }),
  })
  if (open) {
    const kept = store.chats[open]?.messages ?? []
    const messages = kept.map(({ id, me, from, text, time, status, reactions, edited, media, file }) => ({
      id,
      media: media?.kind ?? '',
      file: file ?? '',
      thumb: media?.thumb ?? '',
      wave: media?.wave ? [...Buffer.from(media.wave, 'base64')] : [],
      me,
      from: me ? '' : nameOf(from),
      text,
      day: day(time),
      clock: clock(time),
      status,
      reactions: Object.values(reactions ?? {}).join(''),
      edited: !!edited,
    }))
    say({ chat: open, name: title(thread(open)), group: !!isJidGroup(open), messages })
  }
}

/** Groups' members by chat. Without them Baileys asks WhatsApp for a group's members on every
 * message sent there, which its docs say leads to rate limits and bans. */
const groups = new Map()
const member = jid =>
  sock
    .groupMetadata(jid)
    .then(group => (groups.set(jid, group), group))
    .catch(() => undefined)

const quiet = { level: 'silent', child: () => quiet, trace() {}, debug() {}, info() {}, warn() {}, error() {}, fatal() {} }
const { state, saveCreds } = await useMultiFileAuthState('auth')
// WhatsApp Web's version now, as WhatsApp turns old ones away, else the one Baileys came with.
const latest = await Promise.race([fetchLatestBaileysVersion(), new Promise(done => setTimeout(done, 5000, {}))])
const sock = makeWASocket({
  auth: state,
  logger: quiet,
  // What the phone's linked devices call it: the first is its name there, Ubuntu otherwise.
  browser: ['Quantika', 'Desktop', '1.0'],
  // The phone keeps its notifications.
  markOnlineOnConnect: false,
  shouldIgnoreJid: jid => !!jid && ignored(jid),
  getMessage: async () => undefined,
  cachedGroupMetadata: async jid => groups.get(jid),
  autoConnect: false,
  reconnect: context => {
    const delay = defaultReconnectPolicy(context)
    if (delay !== false) say({ status: 'Reconnecting to WhatsApp…' })
    else if (context.initiatedBy !== 'local') setImmediate(() => stopped(context))
    return delay
  },
  ...(latest.version && { version: latest.version }),
})

const stopped = ({ statusCode, isLoggedIn }) => {
  if (statusCode === DisconnectReason.loggedOut) {
    // The link, the chats and their files, all gone with it.
    for (const kept of ['auth', 'media']) fs.rmSync(kept, { recursive: true, force: true })
    store = fresh()
    dirty = true
    return stop('Signed out of WhatsApp. Enter shows a QR code to link it again.')
  }
  if (statusCode === DisconnectReason.connectionReplaced) {
    return stop('WhatsApp was opened with this link somewhere else. Enter takes it back.')
  }
  if (!isLoggedIn) return stop('The QR code expired. Enter shows a new one.')
  stop(`WhatsApp closed the connection (${statusCode ?? 'no code'}). Enter connects again.`)
}

const me = () => {
  const id = sock.user?.id
  return [sock.user?.name, id && `+${id.split(/[:@]/)[0]}`].filter(Boolean).join(' ')
}
/** Groups only some history named. */
const asked = new Set()
const name = () => {
  for (const kept of Object.values(store.chats)) {
    if (kept.name || !isJidGroup(kept.id) || asked.has(kept.id)) continue
    asked.add(kept.id)
    member(kept.id).then(group => {
      if (!group) return
      kept.name = group.subject
      changed()
    })
  }
}

sock.ev.on('creds.update', saveCreds)
// A group's name or members changed: read again, for the next message sent there.
sock.ev.on('groups.update', updates => updates.forEach(({ id }) => id && member(id)))
sock.ev.on('group-participants.update', ({ id }) => member(id))
sock.ev.on('connection.update', ({ connection, qr }) => {
  if (qr) say({ qr })
  if (connection === 'open') {
    say({ me: me() })
    name()
    tell()
  }
})
sock.ev.on('messaging-history.set', ({ chats, contacts, messages, lidPnMappings }) => {
  lidPnMappings?.forEach(map)
  contacts.forEach(contact)
  chats.forEach(said => chat(said, false))
  messages.forEach(add)
  name()
  changed()
})
sock.ev.on('chats.upsert', chats => {
  chats.forEach(said => chat(said, false))
  name()
  changed()
})
sock.ev.on('chats.update', chats => {
  chats.forEach(said => chat(said, true))
  changed()
})
sock.ev.on('chats.delete', ids => {
  ids.forEach(id => delete store.chats[canonical(id)])
  changed()
})
sock.ev.on('contacts.upsert', people => {
  people.forEach(contact)
  changed()
})
sock.ev.on('contacts.update', people => {
  people.forEach(contact)
  changed()
})
sock.ev.on('lid-mapping.update', mapping => {
  map(mapping)
  changed()
})
sock.ev.on('messages.upsert', ({ messages, type }) => {
  messages.forEach(add)
  // What's new to the user, as a notice, unless its chat is muted.
  for (const said of type === 'notify' ? messages : []) {
    const id = said.key?.remoteJid && canonical(said.key.remoteJid)
    const message = id && !said.key.fromMe && find(id, said.key.id)
    const kept = message && store.chats[id]
    if (!kept || kept.muted > Date.now() / 1000) continue
    const sender = isJidGroup(id) ? `${nameOf(message.from)} in ` : ''
    say({ notify: { chat: id, name: sender + title(kept), text: message.text } })
  }
  changed()
})
sock.ev.on('messages.reaction', reactions => {
  for (const { key, reaction } of reactions) {
    const target = key?.remoteJid && key.id && find(canonical(key.remoteJid), key.id)
    if (target) react(target, reaction)
  }
  changed()
})
sock.ev.on('messages.update', updates => {
  for (const { key, update } of updates) {
    const known = key.remoteJid && key.id && find(canonical(key.remoteJid), key.id)
    if (known && typeof update.status === 'number') known.status = Math.max(known.status, update.status)
  }
  changed()
})

const read = async id => {
  const kept = store.chats[id]
  if (!kept?.unread) return
  const keys = kept.messages.filter(message => !message.me && message.key).slice(-Math.min(kept.unread, 30))
  kept.unread = 0
  changed()
  await sock.readMessages(keys.map(message => message.key)).catch(err => say({ error: `Not marked read: ${err.message}` }))
}
const MIME = {
  '.jpg': 'image/jpeg',
  '.jpeg': 'image/jpeg',
  '.png': 'image/png',
  '.webp': 'image/webp',
  '.gif': 'image/gif',
  '.mp4': 'video/mp4',
  '.mov': 'video/quicktime',
  '.mp3': 'audio/mpeg',
  '.m4a': 'audio/mp4',
  '.ogg': 'audio/ogg; codecs=opus',
  '.opus': 'audio/ogg; codecs=opus',
  '.pdf': 'application/pdf',
  '.csv': 'text/csv',
  '.txt': 'text/plain',
  '.json': 'application/json',
  '.zip': 'application/zip',
}
const EXTENSIONS = Object.fromEntries(Object.entries(MIME).reverse().map(([extension, type]) => [type, extension]))
/** What sends `file`: a photo, a video or a sound as WhatsApp shows them, anything else as a document. */
const attachment = (file, caption) => {
  const extension = path.extname(file).toLowerCase()
  const mimetype = MIME[extension] ?? 'application/octet-stream'
  const kind = mimetype.split('/')[0]
  if (kind === 'image' && !['.webp', '.gif'].includes(extension)) return { image: { url: file }, caption }
  if (kind === 'video') return { video: { url: file }, caption }
  if (kind === 'audio') return { audio: { url: file }, mimetype }
  return { document: { url: file }, mimetype, fileName: path.basename(file), caption }
}
const send = async (id, text, file) => {
  if (!text.trim() && !file) return
  try {
    if (file && !fs.statSync(file).isFile()) throw new Error(`${file} isn't a file`)
    if (isJidGroup(id) && !groups.has(id)) await member(id)
    const sent = await sock.sendMessage(id, file ? attachment(file, text) : { text })
    if (sent) add(sent)
    // Shown from where it is, not fetched back.
    const kept = sent && find(canonical(id), sent.key.id)
    if (kept && file) {
      kept.file = path.resolve(file)
      still(kept)
    }
    changed()
  } catch (err) {
    say({ error: `Not sent: ${err.message}` })
  }
}

/** A still of a video that came without one, by ffmpeg where there's one. */
const still = message => {
  if (message.media?.kind !== 'video' || message.media.thumb) return
  const thumb = path.resolve('media', `${named(message.id)}.thumb.jpg`)
  const args = ['-y', '-loglevel', 'error', '-i', message.file, '-vf', 'thumbnail,scale=480:-2', '-frames:v', '1', thumb]
  execFile('ffmpeg', args, { timeout: 30_000 }, err => {
    if (err) return
    message.media.thumb = thumb
    changed()
  })
}

/** The messages whose files are being fetched. */
const fetching = new Set()
const fetchFile = async (chat, id, view) => {
  const message = find(chat, id)
  if (!message?.media || fetching.has(id)) return
  const seen = () => say({ view: message.file, id, media: message.media.kind })
  if (message.file && fs.existsSync(message.file)) return view && seen()
  const content = proto.Message.decode(Buffer.from(message.media.raw, 'base64'))
  // Unasked, only what WhatsApp fetches itself: no long video for a still.
  if (!view && numeric(content.videoMessage?.fileLength) > SMALL) return
  fetching.add(id)
  try {
    const ctx = { logger: quiet, reuploadRequest: sock.updateMediaMessage }
    const bytes = await downloadMediaMessage({ key: message.key, message: content }, 'buffer', {}, ctx)
    const { mimetype, name } = message.media
    const extension = path.extname(name) || EXTENSIONS[mimetype] || EXTENSIONS[mimetype.split(';')[0]] || ''
    const file = path.resolve('media', `${named(id)}${extension}`)
    fs.writeFileSync(file, bytes)
    message.file = file
    still(message)
    changed()
    if (view) seen()
  } catch (err) {
    if (view) say({ error: `Couldn't fetch the ${message.media.kind}: ${err.message}` })
  } finally {
    fetching.delete(id)
  }
}

readline
  .createInterface({ input: process.stdin })
  .on('line', line => {
    let ask
    try {
      ask = JSON.parse(line)
    } catch {
      return
    }
    if ('open' in ask) {
      open = ask.open ? canonical(String(ask.open)) : null
      tell()
    }
    if (ask.read) read(canonical(String(ask.read)))
    if (ask.send) send(canonical(String(ask.send)), String(ask.text ?? ''), ask.file ? String(ask.file) : null)
    if (ask.fetch && open) fetchFile(open, String(ask.fetch), !!ask.view)
    // Off the phone's linked devices, then gone from here as when the phone signs it out.
    if (ask.logout) sock.logout().catch(() => {}).finally(() => stopped({ statusCode: DisconnectReason.loggedOut }))
  })
  .on('close', quit)

setInterval(save, 3000).unref()
say({ status: 'Connecting to WhatsApp…' })
sock.connect().catch(err => {
  // Its QR codes ran out before a phone scanned one.
  const expired = !state.creds.me && err?.output?.statusCode === DisconnectReason.timedOut
  stop(expired ? 'The QR code expired. Enter shows a new one.' : `Couldn't connect to WhatsApp: ${err.message}`)
})
