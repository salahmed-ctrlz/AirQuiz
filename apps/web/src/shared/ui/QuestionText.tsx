import { type Inline, parseBlocks } from '@shared/lib/text';
import './QuestionText.css';

function inline(nodes: Inline[]) {
  return nodes.map((node, i) => {
    // The list is rebuilt whole whenever the text changes, so positions are stable keys.
    const key = `${node.type}-${i}`;
    if (node.type === 'text') return node.text;
    if (node.type === 'code') {
      return (
        <code key={key} dir="ltr">
          {node.text}
        </code>
      );
    }
    if (node.type === 'bold') return <strong key={key}>{inline(node.children)}</strong>;
    return <em key={key}>{inline(node.children)}</em>;
  });
}

interface Props {
  text: string;
  /** For use inside a label or button, where block elements are not allowed. */
  phrasing?: boolean;
}

/**
 * Teacher-written text with line breaks, **bold**, *italic*, `code` and fenced
 * blocks. Its direction follows its own first letter, not the interface.
 */
export function QuestionText({ text, phrasing }: Props) {
  const Wrapper = phrasing ? 'span' : 'div';
  return (
    <Wrapper class="qtext" dir="auto">
      {parseBlocks(text).map((block, i) => {
        const key = `${block.type}-${i}`;
        if (block.type === 'code') {
          return (
            <code key={key} class="qtext__block" dir="ltr">
              {block.text}
            </code>
          );
        }
        return (
          <span key={key} class="qtext__lines">
            {block.lines.map((line, n) => (
              <span key={n} class="qtext__line">
                {line.length ? inline(line) : <br />}
              </span>
            ))}
          </span>
        );
      })}
    </Wrapper>
  );
}
