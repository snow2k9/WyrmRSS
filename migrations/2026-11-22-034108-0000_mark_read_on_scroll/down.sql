UPDATE
    settings
SET
    read_mode = 'on_open'
WHERE
    read_mode = 'on_scroll';

