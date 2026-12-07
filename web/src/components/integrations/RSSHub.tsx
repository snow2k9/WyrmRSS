import { ToggleOption } from "../common/ToggleOption";

interface Props {
  enabled: boolean;
  onEnabledChange: (enabled: boolean) => void;
  url: string;
  onUrlChange: (url: string) => void;
  canEdit: boolean;
}

/** RSSHub fields of the Integrations form. The URL is kept while toggled off, so re-enabling restores it. */
export function RSSHub({ enabled, onEnabledChange, url, onUrlChange, canEdit }: Props) {
  return (
    <>
      <h2 className="settings-section-title">RSSHub</h2>
      <ToggleOption checked={enabled} disabled={!canEdit} onChange={onEnabledChange}>
        Enabled
      </ToggleOption>
      {enabled && (
        <div className="settings-field">
          <label htmlFor="rsshub-instance">Instance URL</label>
          <input
            id="rsshub-instance"
            type="url"
            required
            disabled={!canEdit}
            value={url}
            onChange={(e) => onUrlChange(e.target.value)}
            placeholder="https://rsshub.app"
          />
        </div>
      )}
      <p className="settings-hint">Feeds added as rsshub:// links pause while this is off.</p>
    </>
  );
}
