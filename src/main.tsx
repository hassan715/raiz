import React from 'react';
import ReactDOM from 'react-dom/client';
import App from './App';
import { VaultProvider } from './context/VaultContext';
import { ToastProvider } from './context/ToastContext';
import '@fontsource-variable/inter';
import './App.css';
import { trackKeyboardFocus } from './utils/focus';

trackKeyboardFocus();

ReactDOM.createRoot(document.getElementById('root') as HTMLElement).render(
  <React.StrictMode>
    <VaultProvider>
      <ToastProvider>
        <App />
      </ToastProvider>
    </VaultProvider>
  </React.StrictMode>
);
