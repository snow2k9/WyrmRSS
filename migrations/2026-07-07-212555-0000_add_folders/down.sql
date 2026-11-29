ALTER TABLE post_archive
    ADD COLUMN tag text;

ALTER TABLE post_archive
    ADD COLUMN tag_color text;

ALTER TABLE feeds
    ADD COLUMN tag text;

ALTER TABLE feeds
    ADD COLUMN tag_color text;

UPDATE
    feeds
SET
    tag = folders.name
FROM
    folders
WHERE
    feeds.folder_id = folders.id;

ALTER TABLE feeds
    DROP COLUMN folder_id;

DROP TABLE folders;

