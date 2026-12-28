import '@shared/styles/fonts.css';
import '@shared/styles/tokens.css';
import '@shared/styles/base.css';
import '@shared/styles/controls.css';
import { Mark } from '@shared/ui/Mark';
import { render } from 'preact';

const root = document.getElementById('app');
if (root) render(<Mark size={48} />, root);
