import { cleanup, fireEvent, render, within } from '@testing-library/preact';
import { act } from 'preact/test-utils';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { App } from './App';
import { install } from './dev/mock';
import { cleanCode, codeFromPath } from './route';

const real = { fetch: window.fetch, socket: window.WebSocket };
const wait = (ms = 600) =>
  act(async () => {
    await vi.advanceTimersByTimeAsync(ms);
  });

beforeEach(() => vi.useFakeTimers());
afterEach(() => {
  cleanup();
  vi.useRealTimers();
  window.fetch = real.fetch;
  window.WebSocket = real.socket;
  history.replaceState(null, '', '/');
  localStorage.clear();
});

describe('routes', () => {
  it('reads the code from a QR link', () => {
    expect(codeFromPath('/j/482913')).toBe('482913');
    expect(codeFromPath('/j/48291')).toBeNull();
    expect(codeFromPath('/')).toBeNull();
    expect(cleanCode(' 48-29 ١٣9999')).toBe('482913');
  });
});

describe('a student sitting an exam', () => {
  it('joins by typing the code and name', async () => {
    install('join');
    const view = render(<App />);
    fireEvent.input(view.getByLabelText('Quiz code'), { target: { value: '482913' } });
    await wait();
    fireEvent.click(view.getByText('Join'));
    expect(view.getByText('Write your name.')).toBeTruthy();
    fireEvent.input(view.getByLabelText('Your name'), { target: { value: 'Lina Haddad' } });
    fireEvent.click(view.getByRole('radio', { name: '10B' }));
    fireEvent.click(view.getByText('Join'));
    await wait();
    expect(JSON.parse(localStorage.getItem('airquiz.me') ?? '{}').fields.class).toBe('10B');
    expect(localStorage.getItem('airquiz.play')).toContain('482913');
  });

  it('explains a wrong code', async () => {
    install('join');
    const view = render(<App />);
    fireEvent.input(view.getByLabelText('Quiz code'), { target: { value: '000000' } });
    await wait();
    expect(view.getByRole('alert').textContent).toMatch(/No quiz uses this code/);
  });

  it('answers, reviews what is blank, confirms and submits', async () => {
    install('exam');
    const view = render(<App />);
    await wait();
    expect(view.getByText('Question 1 of 10')).toBeTruthy();
    fireEvent.click(view.getByRole('radio', { name: /Nitrogen/ }));
    await wait();
    expect(view.getByText('Saved')).toBeTruthy();

    fireEvent.click(view.getByRole('button', { name: 'All questions' }));
    fireEvent.click(within(view.getByRole('dialog')).getByText('Finish'));
    expect(view.getByText('Check your answers')).toBeTruthy();
    expect(view.getByText('5 questions are not answered')).toBeTruthy();
    expect(view.getByText('1 question is partly answered')).toBeTruthy();
    expect(view.getByText('1 question is flagged')).toBeTruthy();

    fireEvent.click(view.getByRole('button', { name: 'Submit' }));
    const confirm = view.getByRole('dialog');
    expect(confirm.textContent).toMatch(/6 questions are not finished/);
    fireEvent.click(within(confirm).getByRole('button', { name: 'Submit' }));
    expect(view.getByText('Sending your answers')).toBeTruthy();
    await wait(1500);
    expect(view.getByRole('heading', { name: 'Submitted' })).toBeTruthy();
  });

  it('cannot go back when the quiz forbids it, and is warned about blanks', async () => {
    install('noback');
    const view = render(<App />);
    await wait();
    // Resumes where the answers stop: the matching question, partly done.
    expect(view.getByText('Question 1 of 10')).toBeTruthy();
    expect(view.queryByText('Previous')).toBeNull();
    fireEvent.click(view.getByText('Next'));
    expect(view.getByText('Question 2 of 10')).toBeTruthy();
    fireEvent.click(view.getByText('Next'));
    fireEvent.click(view.getByText('Next'));
    expect(view.getByText('Question 4 of 10')).toBeTruthy();
    fireEvent.click(view.getByText('Next'));
    expect(view.getByRole('dialog').textContent).toMatch(/cannot come back/);
    fireEvent.click(view.getByText('Move on'));
    expect(view.getByText('Question 5 of 10')).toBeTruthy();
  });

  it('keeps the exam on screen when the connection drops', async () => {
    install('offline');
    const view = render(<App />);
    await wait(3000);
    expect(view.getByText('Not connected. Everything you answered is saved.')).toBeTruthy();
    fireEvent.click(view.getByRole('radio', { name: /Oxygen/ }));
    expect(view.getByText('Not connected, 1 answer waiting on this phone')).toBeTruthy();
  });

  it.each([
    ['lobby', 'You are in'],
    ['pending', 'Waiting for your teacher'],
    ['paused', 'Paused'],
    ['over', 'The quiz has ended'],
    ['results', 'Your results'],
    ['board', 'Leaderboard'],
    ['removed', 'You were removed'],
    ['replaced', 'Opened on another device'],
  ])('shows the %s screen', async (scenario, heading) => {
    install(scenario);
    const view = render(<App />);
    await wait();
    expect(view.getByRole('heading', { name: heading })).toBeTruthy();
  });

  it.each([
    ['live', 'Question 3 of 10'],
    ['reveal', 'Correct. You earned 1 point.'],
    ['lastminute', '0:48'],
  ])('shows the %s state', async (scenario, text) => {
    install(scenario);
    const view = render(<App />);
    await wait();
    expect(view.getByText(text)).toBeTruthy();
  });
});
