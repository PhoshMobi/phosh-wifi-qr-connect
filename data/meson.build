datadir = get_option('datadir')

config_data = configuration_data()
config_data.set('APP_ID', app_id)

desktop_file = i18n.merge_file(
  input: configure_file(
    input: f'@app_id@.desktop.in.in',
    output: f'@app_id@.desktop.in',
    configuration: config_data,
  ),
  output: '@0@.desktop'.format(app_id),
  type: 'desktop',
  po_dir: '../po',
  install: true,
  install_dir: join_paths(datadir, 'applications'),
)

desktop_utils = find_program('desktop-file-validate', required: false)
if desktop_utils.found()
  test('Validate desktop file', desktop_utils, args: [desktop_file])
endif

