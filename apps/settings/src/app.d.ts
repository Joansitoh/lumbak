// See https://svelte.dev/docs/kit/types#app.d.ts
declare global {
  namespace App {
    /** Settings' history entries (lib/pages/state.svelte.ts `navigate`): a page and the view
     *  open in it. */
    interface PageState {
      page?: number;
      view?: string | null;
    }
  }
}

export {};
