import '../css/app.css';
import { createInertiaApp, router } from '@inertiajs/react';
import { createRoot } from 'react-dom/client';

let currentCsrfToken = '';

router.on('navigate', (event) => {
  const token = event.detail.page.props.csrf_token;
  if (typeof token === 'string') {
    currentCsrfToken = token;
  }
});

router.on('before', (event) => {
  if (currentCsrfToken) {
    event.detail.visit.headers['X-CSRF-TOKEN'] = currentCsrfToken;
  }
});

createInertiaApp({
  resolve: (name) => {
    const pages = import.meta.glob('./Pages/**/*.tsx', { eager: true });
    return pages[`./Pages/${name}.tsx`];
  },
  setup({ el, App, props }) {
    const initialToken = props.initialPage.props.csrf_token;
    if (typeof initialToken === 'string') {
      currentCsrfToken = initialToken;
    }
    createRoot(el).render(<App {...props} />);
  },
});
