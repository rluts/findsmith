import type { ContentDir, SideLine } from '../types/api'

const Fragments = ({ items }: { items: {text: string; emphasized: boolean}[] }) => <>{items.map((item, index) => item.emphasized ? <mark key={index}>{item.text}</mark> : <span key={index}>{item.text}</span>)}</>

// As in MediaWiki, the columns follow the interface direction and the text follows the wiki's.
export function SideDiff({ lines, dir }: { lines: SideLine[]; dir: ContentDir }) {
  return <div className="side-diff">{lines.map((line, index) => <div className="diff-row" key={index}>
    <div className={`diff-cell ${line.left_kind}`}><i>{line.left_number}</i><b>{line.left_marker}</b><code dir={dir}><Fragments items={line.left_fragments} /></code></div>
    <div className={`diff-cell ${line.right_kind}`}><i>{line.right_number}</i><b>{line.right_marker}</b><code dir={dir}><Fragments items={line.right_fragments} /></code></div>
  </div>)}</div>
}
