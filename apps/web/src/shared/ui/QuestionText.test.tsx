import { cleanup, render } from '@testing-library/preact';
import { afterEach, describe, expect, it } from 'vitest';
import { QuestionText } from './QuestionText';

afterEach(cleanup);

describe('QuestionText', () => {
  it('takes its direction from the text', () => {
    const { container } = render(<QuestionText text="ما هذا؟" />);
    expect(container.firstElementChild?.getAttribute('dir')).toBe('auto');
  });

  it('builds elements and never parses HTML', () => {
    const { container } = render(<QuestionText text={'**b** <script>x</script>\n```\n<b>\n```'} />);
    expect(container.querySelector('strong')?.textContent).toBe('b');
    expect(container.querySelector('script')).toBeNull();
    expect(container.querySelector('b')).toBeNull();
    expect(container.querySelector('.qtext__block')?.textContent).toBe('<b>');
  });

  it('uses only phrasing elements inside labels', () => {
    const { container } = render(<QuestionText text={'a\nb\n```\nc\n```'} phrasing />);
    expect(container.querySelector('div, p, pre')).toBeNull();
  });
});
