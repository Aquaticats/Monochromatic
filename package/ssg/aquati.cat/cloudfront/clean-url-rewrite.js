// package/ssg/aquati.cat/cloudfront/clean-url-rewrite.template.js
// Rendered by `publish:cloudfront-function` into clean-url-rewrite.js; edit this
// file, never that one. The suite `test:cloudfront-function` fails when the two
// disagree, so a language added to the content reaches the distribution.
//
// The build writes flat files: <lang>/index.html for each language index,
// <lang>/<name>.html and <lang>/tag/<tag>.html for pages, <name>.html at the
// root. So only a directory index needs "/index.html"; every other clean URL
// needs ".html".
//
// DIRECTORY_INDEXES is generated from the languages the content holds, plus the
// root, because a hand-typed list is what this replaces.
var DIRECTORY_INDEXES = ['/ca', '/en', '/zh', '/'];

function handler(event) {
  var request = event.request;
  var uri = request.uri;
  if (uri.endsWith('/')) {
    request.uri = uri + 'index.html';
    return request;
  }
  if (DIRECTORY_INDEXES.indexOf(uri) !== -1) {
    request.uri = uri + '/index.html';
    return request;
  }
  if (uri.lastIndexOf('.') <= uri.lastIndexOf('/')) {
    request.uri = uri + '.html';
  }
  return request;
}
