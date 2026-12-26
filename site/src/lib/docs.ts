// The docs, in the order the Explorer lists them: the repo's docs/*.md, README.md first.
import { getCollection } from 'astro:content';

const ORDER = ['readme', 'app', 'widgets', 'architecture', 'data', 'strategies', 'trading', 'live', 'roadmap'];

export async function docs() {
  const all = await getCollection('docs');
  return all
    .map((entry) => ({
      entry,
      url: entry.id === 'readme' ? '/docs/' : `/docs/${entry.id}/`,
      file: `${entry.id === 'readme' ? 'README' : entry.id}.md`,
      title: entry.body?.match(/^# (.+)$/m)?.[1] ?? entry.id,
    }))
    .sort((a, b) => (ORDER.indexOf(a.entry.id) + 1 || 99) - (ORDER.indexOf(b.entry.id) + 1 || 99));
}
