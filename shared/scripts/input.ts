import Alpine from 'alpinejs';
import AjaxPlugin from '@zachleat/alpine-ajax';

// Initialize Alpine with AJAX plugin
Alpine.plugin(AjaxPlugin);

// Global utilities
declare global {
  interface Window {
    showConfirmDialog: (title: string, message: string, onConfirm: () => void) => void;
  }
}

// Confirmation dialog component
window.showConfirmDialog = (title: string, message: string, onConfirm: () => void) => {
  const dialog = document.createElement('div');
  dialog.setAttribute('x-data', 'confirmDialog()');
  dialog.setAttribute('x-show', 'open');
  dialog.setAttribute('@click.outside', 'close()');
  dialog.innerHTML = `
    <div class="modal-overlay" @click="close()">
      <div class="modal" @click.stop>
        <div class="modal-header p-6 border-b border-gray-200">
          <h2 class="text-lg font-semibold">${title}</h2>
        </div>
        <div class="modal-body p-6">
          <p class="text-gray-700">${message}</p>
        </div>
        <div class="modal-footer flex gap-3 justify-end p-6 border-t border-gray-200 bg-gray-50">
          <button class="btn btn-secondary" @click="close()">Cancel</button>
          <button class="btn btn-danger" @click="confirm()">Delete</button>
        </div>
      </div>
    </div>
  `;
  document.body.appendChild(dialog);

  Alpine.addInitializerMagic(({ Alpine: AlpineInstance }) => {
    AlpineInstance.effect(() => {
      AlpineInstance.store('confirmDialog', {
        open: true,
        close() {
          dialog.remove();
        },
        confirm() {
          onConfirm();
          dialog.remove();
        },
      });
    });
  });

  Alpine.init();
};

// Form validation component
Alpine.data('formValidator', () => ({
  errors: {} as Record<string, string>,

  validateEmail(email: string): boolean {
    const emailRegex = /^[^\s@]+@[^\s@]+\.[^\s@]+$/;
    return emailRegex.test(email);
  },

  validateRequired(value: string, fieldName: string): boolean {
    if (!value || value.trim().length === 0) {
      this.errors[fieldName] = `${fieldName} is required`;
      return false;
    }
    delete this.errors[fieldName];
    return true;
  },

  validateMinLength(value: string, fieldName: string, minLength: number): boolean {
    if (value.length < minLength) {
      this.errors[fieldName] = `${fieldName} must be at least ${minLength} characters`;
      return false;
    }
    delete this.errors[fieldName];
    return true;
  },

  validateField(value: string, fieldName: string, rules: string[]): boolean {
    let isValid = true;

    for (const rule of rules) {
      if (rule === 'required') {
        isValid = this.validateRequired(value, fieldName) && isValid;
      } else if (rule === 'email') {
        if (!this.validateEmail(value)) {
          this.errors[fieldName] = 'Invalid email address';
          isValid = false;
        } else {
          delete this.errors[fieldName];
        }
      } else if (rule.startsWith('minLength:')) {
        const minLength = parseInt(rule.split(':')[1], 10);
        isValid = this.validateMinLength(value, fieldName, minLength) && isValid;
      }
    }

    return isValid;
  },

  hasErrors(): boolean {
    return Object.keys(this.errors).length > 0;
  },

  getError(fieldName: string): string | undefined {
    return this.errors[fieldName];
  },

  clearErrors(): void {
    this.errors = {};
  },
}));

// Delete confirmation component
Alpine.data('deleteButton', () => ({
  isLoading: false,

  async handleDelete(url: string, onSuccess?: () => void): Promise<void> {
    this.isLoading = true;
    try {
      const response = await fetch(url, {
        method: 'DELETE',
        headers: {
          'Content-Type': 'application/json',
        },
      });

      if (!response.ok) {
        throw new Error(`Delete failed with status ${response.status}`);
      }

      if (onSuccess) {
        onSuccess();
      } else {
        window.location.reload();
      }
    } catch (error) {
      console.error('Delete error:', error);
      alert('Failed to delete. Please try again.');
    } finally {
      this.isLoading = false;
    }
  },
}));

// Modal component
Alpine.data('modal', () => ({
  open: false,

  toggle(): void {
    this.open = !this.open;
  },

  show(): void {
    this.open = true;
  },

  hide(): void {
    this.open = false;
  },

  close(): void {
    this.open = false;
  },
}));

// Toast notification component
Alpine.data('toast', () => ({
  message: '',
  type: 'info' as 'info' | 'success' | 'warning' | 'error',
  visible: false,
  timeout: null as NodeJS.Timeout | null,

  show(msg: string, toastType: 'info' | 'success' | 'warning' | 'error' = 'info', duration = 3000): void {
    this.message = msg;
    this.type = toastType;
    this.visible = true;

    if (this.timeout) {
      clearTimeout(this.timeout);
    }

    this.timeout = setTimeout(() => {
      this.hide();
    }, duration);
  },

  hide(): void {
    this.visible = false;
  },
}));

// Dropdown/menu component
Alpine.data('dropdown', () => ({
  open: false,

  toggle(): void {
    this.open = !this.open;
  },

  close(): void {
    this.open = false;
  },

  open_menu(): void {
    this.open = true;
  },
}));

// Initialize Alpine
Alpine.start();

export default Alpine;
