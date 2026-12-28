import type { ComponentChildren } from 'preact';
import { useEffect, useLayoutEffect, useRef, useState } from 'preact/hooks';

export interface MenuItem {
  label: string;
  run?: () => void;
  /** Renders a link, so downloads keep the browser's own behaviour. */
  href?: string;
  danger?: boolean;
}

interface Props {
  label: string;
  items: MenuItem[];
  class?: string;
  children: ComponentChildren;
}

export function Menu({ label, items, class: className, children }: Props) {
  const [open, setOpen] = useState(false);
  const button = useRef<HTMLButtonElement>(null);
  const list = useRef<HTMLDivElement>(null);

  // Placed with fixed coordinates so scrolling tables cannot clip it.
  useLayoutEffect(() => {
    const menu = list.current;
    const anchor = button.current?.getBoundingClientRect();
    if (!open || !menu || !anchor) return;
    const { offsetWidth: width, offsetHeight: height } = menu;
    const rtl = document.documentElement.dir === 'rtl';
    const wanted = rtl ? anchor.left : anchor.right - width;
    const below = anchor.bottom + 4;
    const top = below + height > innerHeight - 8 ? anchor.top - height - 4 : below;
    menu.style.left = `${Math.max(8, Math.min(wanted, innerWidth - width - 8))}px`;
    menu.style.top = `${Math.max(8, top)}px`;
    (menu.querySelector('[role="menuitem"]') as HTMLElement | null)?.focus();
  }, [open]);

  useEffect(() => {
    if (!open) return;
    const outside = (event: Event) => {
      const target = event.target as Node;
      if (!list.current?.contains(target) && !button.current?.contains(target)) setOpen(false);
    };
    const gone = () => setOpen(false);
    document.addEventListener('pointerdown', outside);
    addEventListener('scroll', gone, true);
    addEventListener('resize', gone);
    return () => {
      document.removeEventListener('pointerdown', outside);
      removeEventListener('scroll', gone, true);
      removeEventListener('resize', gone);
    };
  }, [open]);

  const onKeyDown = (event: KeyboardEvent) => {
    if (event.key === 'Escape' || event.key === 'Tab') {
      setOpen(false);
      button.current?.focus();
      if (event.key === 'Escape') event.preventDefault();
      return;
    }
    const step = event.key === 'ArrowDown' ? 1 : event.key === 'ArrowUp' ? -1 : 0;
    if (!step) return;
    event.preventDefault();
    const all = [...(list.current?.querySelectorAll<HTMLElement>('[role="menuitem"]') ?? [])];
    const at = all.indexOf(document.activeElement as HTMLElement);
    all[(at + step + all.length) % all.length]?.focus();
  };

  const pick = (item: MenuItem) => {
    setOpen(false);
    button.current?.focus();
    item.run?.();
  };

  return (
    <>
      <button
        ref={button}
        type="button"
        class={className ?? 'btn btn--quiet btn--icon'}
        aria-haspopup="menu"
        aria-expanded={open}
        aria-label={label}
        onClick={() => setOpen(!open)}
      >
        {children}
      </button>
      {open && (
        <div ref={list} class="menu" role="menu" tabIndex={-1} onKeyDown={onKeyDown}>
          {items.map((item) =>
            item.href ? (
              <a
                key={item.label}
                role="menuitem"
                class="menu__item"
                href={item.href}
                download
                onClick={() => setOpen(false)}
              >
                {item.label}
              </a>
            ) : (
              <button
                key={item.label}
                type="button"
                role="menuitem"
                class={item.danger ? 'menu__item menu__item--danger' : 'menu__item'}
                onClick={() => pick(item)}
              >
                {item.label}
              </button>
            ),
          )}
        </div>
      )}
    </>
  );
}
